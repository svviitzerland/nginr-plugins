//! Zones of the Hetzner Console, through the Cloud API.
//! The older dns.hetzner.com was shut down in 2026.

use nginr_plugin::{Address, Dns, Point, Task, Value, fetch, json};

const API: &str = "https://api.hetzner.cloud/v1";

pub struct Hetzner;
nginr_plugin::plugin!(Hetzner {
    name: "hetzner",
    about: "DNS records at Hetzner",
    does: [dns, address],
    hosts: ["api.hetzner.cloud"],
    args: ["api token"],
    wait: 30,
});

fn call(args: &[String], method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
    let auth = format!("Bearer {}", args[0]);
    let headers = [
        ("authorization", auth.as_str()),
        ("content-type", "application/json"),
    ];
    let body = body.map(|b| b.to_string()).unwrap_or_default();
    let r = fetch(method, &format!("{API}{path}"), &headers, &body)?;
    let v = r.json();
    match (r.is_ok(), v["error"]["message"].as_str()) {
        (true, _) => Ok(v),
        (_, Some(why)) => Err(format!("{}: {why}", r.status)),
        _ => Err(format!("the API answered {}", r.status)),
    }
}

impl Dns for Hetzner {
    fn present(t: &Task) -> Result<Value, String> {
        for (zone, name) in t.zones() {
            let v = call(&t.args, "GET", &format!("/zones?name={zone}"), None)?;
            let Some(id) = v["zones"][0]["id"].as_i64() else {
                continue;
            };
            let set = format!("/zones/{id}/rrsets/{name}/TXT/actions");
            let rec = json!([{"value": format!("\"{}\"", t.value)}]);
            let body = json!({"ttl": 60, "records": rec});
            call(&t.args, "POST", &format!("{set}/add_records"), Some(body))?;
            return Ok(json!(set));
        }
        Err(format!("the token has no zone for {}", t.name))
    }

    fn cleanup(t: &Task, state: Value) -> Result<(), String> {
        let set = state.as_str().unwrap_or("");
        let body = json!({"records": [{"value": format!("\"{}\"", t.value)}]});
        call(
            &t.args,
            "POST",
            &format!("{set}/remove_records"),
            Some(body),
        )
        .map(|_| ())
    }
}

impl Address for Hetzner {
    fn address(p: &Point) -> Result<(), String> {
        for (zone, name) in p.zones() {
            let v = call(&p.args, "GET", &format!("/zones?name={zone}"), None)?;
            let Some(id) = v["zones"][0]["id"].as_i64() else {
                continue;
            };
            let name = if name.is_empty() { "@" } else { name };
            let sets = format!("/zones/{id}/rrsets");
            let recs = json!([{"value": p.ip}]);
            let set = format!("{sets}/{name}/{}/actions/set_records", p.kind);
            let r = call(&p.args, "POST", &set, Some(json!({"records": recs})));
            return match r {
                Err(e) if e.starts_with("404") => {
                    let new = json!({"name": name, "type": p.kind, "ttl": 60, "records": recs});
                    call(&p.args, "POST", &sets, Some(new)).map(|_| ())
                }
                r => r.map(|_| ()),
            };
        }
        Err(format!("the token has no zone for {}", p.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nginr_plugin::test::{point, serve, task};

    #[test]
    fn a_record_comes_and_goes() {
        serve(|r| {
            assert_eq!(r["headers"]["authorization"], "Bearer tok");
            let body: Value = serde_json(r);
            match (r["method"].as_str().unwrap(), r["url"].as_str().unwrap()) {
                ("GET", "https://api.hetzner.cloud/v1/zones?name=example.com") => {
                    (200, json!({"zones": [{"id": 7}]}).to_string())
                }
                ("GET", _) => (200, json!({"zones": []}).to_string()),
                ("POST", u) => {
                    let set = "https://api.hetzner.cloud/v1/zones/7/rrsets/_acme-challenge.a/TXT/actions/";
                    let what = u.strip_prefix(set).unwrap();
                    assert!(["add_records", "remove_records"].contains(&what));
                    assert_eq!(body["records"], json!([{"value": "\"v\""}]));
                    (201, "{}".into())
                }
                other => panic!("{other:?}"),
            }
        });
        let t = task("_acme-challenge.a.example.com", "v", &["tok"]);
        let state = Hetzner::present(&t).unwrap();
        Hetzner::cleanup(&t, state).unwrap();
        let t = task("_acme-challenge.other.org", "v", &["tok"]);
        assert!(Hetzner::present(&t).unwrap_err().contains("no zone"));
    }

    #[test]
    fn a_wrong_token_is_told() {
        serve(|_| {
            (
                401,
                json!({"error": {"message": "unable to authenticate"}}).to_string(),
            )
        });
        let e = Hetzner::present(&task("_acme-challenge.a.com", "v", &["x"])).unwrap_err();
        assert_eq!(e, "401: unable to authenticate");
    }

    #[test]
    fn an_address_is_made_or_changed() {
        let there = std::cell::Cell::new(false);
        serve(move |r| {
            let u = r["url"].as_str().unwrap();
            let body = serde_json(r);
            if r["method"] == "GET" {
                let ours = u.ends_with("=example.com");
                let z = if ours { json!([{"id": 7}]) } else { json!([]) };
                return (200, json!({"zones": z}).to_string());
            }
            assert_eq!(body["records"], json!([{"value": "192.0.2.1"}]));
            match u.strip_prefix(&format!("{API}/zones/7/rrsets")).unwrap() {
                "" => {
                    assert_eq!((&body["name"], &body["type"]), (&json!("@"), &json!("A")));
                    there.set(true);
                    (201, "{}".into())
                }
                "/@/A/actions/set_records" if there.get() => (201, "{}".into()),
                "/@/A/actions/set_records" => {
                    (404, json!({"error": {"message": "not found"}}).to_string())
                }
                o => panic!("{o}"),
            }
        });
        let p = point("example.com", "192.0.2.1", &["tok"]);
        Hetzner::address(&p).unwrap();
        Hetzner::address(&p).unwrap();
        let p = point("a.other.org", "192.0.2.1", &["tok"]);
        assert!(Hetzner::address(&p).is_err());
    }

    fn serde_json(r: &Value) -> Value {
        nginr_plugin::serde_json::from_str(r["body"].as_str().unwrap()).unwrap_or_default()
    }
}
