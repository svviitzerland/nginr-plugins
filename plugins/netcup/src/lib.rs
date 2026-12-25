//! netcup, through the CCP API. Its name servers take up to 15 minutes to show a new record.

use nginr_plugin::{Address, Dns, Point, Task, Value, fetch, json};

const API: &str = "https://ccp.netcup.net/run/webservice/servers/endpoint.php?JSON";

pub struct Netcup;
nginr_plugin::plugin!(Netcup {
    name: "netcup",
    about: "DNS records at netcup",
    does: [dns, address],
    hosts: ["ccp.netcup.net"],
    args: ["customer number", "api key", "api password"],
    wait: 900,
});

fn call(args: &[String], action: &str, session: &str, more: Value) -> Result<Value, String> {
    let mut param = json!({"customernumber": args[0], "apikey": args[1]});
    if !session.is_empty() {
        param["apisessionid"] = json!(session);
    }
    for (k, v) in more.as_object().into_iter().flatten() {
        param[k] = v.clone();
    }
    let body = json!({"action": action, "param": param}).to_string();
    let headers = [("content-type", "application/json")];
    let mut v = fetch("POST", API, &headers, &body)?.ok()?.json();
    if v["status"] == "success" {
        return Ok(v["responsedata"].take());
    }
    let why = v["longmessage"].as_str().unwrap_or("no reason given");
    Err(format!("{action}: {why}"))
}

/// Do something in a session, and end it whatever happens.
fn session<T>(args: &[String], f: impl Fn(&str) -> Result<T, String>) -> Result<T, String> {
    let v = call(args, "login", "", json!({"apipassword": args[2]}))?;
    let id = v["apisessionid"].as_str().ok_or("login: no session")?;
    let r = f(id);
    let _ = call(args, "logout", id, Value::Null);
    r
}

impl Dns for Netcup {
    fn present(t: &Task) -> Result<Value, String> {
        session(&t.args, |id| {
            let mut last = String::new();
            for (zone, name) in t.zones() {
                if let Err(e) = call(&t.args, "infoDnsZone", id, json!({"domainname": zone})) {
                    last = e;
                    continue;
                }
                // what is not named here stays as it is
                let rec = json!([{"hostname": name, "type": "TXT", "destination": t.value}]);
                let set = json!({"domainname": zone, "dnsrecordset": {"dnsrecords": rec}});
                call(&t.args, "updateDnsRecords", id, set)?;
                return Ok(json!(zone));
            }
            Err(format!("the account has no zone for {} ({last})", t.name))
        })
    }

    fn cleanup(t: &Task, zone: Value) -> Result<(), String> {
        session(&t.args, |id| {
            let v = call(&t.args, "infoDnsRecords", id, json!({"domainname": zone}))?;
            let all = v["dnsrecords"].as_array().into_iter().flatten();
            let name = zone.as_str().and_then(|z| t.name.strip_suffix(z));
            let name = name.unwrap_or("").trim_end_matches('.');
            let ours = all.filter(|r| {
                r["type"] == "TXT" && r["hostname"] == name && r["destination"] == t.value.as_str()
            });
            let ours: Vec<Value> = ours
                .cloned()
                .map(|mut r| {
                    r["deleterecord"] = json!(true);
                    r
                })
                .collect();
            if ours.is_empty() {
                return Ok(());
            }
            let set = json!({"domainname": zone, "dnsrecordset": {"dnsrecords": ours}});
            call(&t.args, "updateDnsRecords", id, set).map(|_| ())
        })
    }
}

impl Address for Netcup {
    fn address(p: &Point) -> Result<(), String> {
        session(&p.args, |id| {
            let mut last = String::new();
            for (zone, name) in p.zones() {
                let at = json!({"domainname": zone});
                if let Err(e) = call(&p.args, "infoDnsZone", id, at.clone()) {
                    last = e;
                    continue;
                }
                let name = if name.is_empty() { "@" } else { name };
                let v = call(&p.args, "infoDnsRecords", id, at)?;
                let all = v["dnsrecords"].as_array().into_iter().flatten();
                let same = |r: &&Value| r["type"] == p.kind.as_str() && r["hostname"] == name;
                let mut recs: Vec<Value> = all.filter(same).cloned().collect();
                // the first one is changed, there should be no others
                match recs.as_mut_slice() {
                    [] => recs.push(json!({"hostname": name, "type": p.kind, "destination": p.ip})),
                    [one] if one["destination"] == p.ip.as_str() => return Ok(()),
                    [one, more @ ..] => {
                        one["destination"] = json!(p.ip);
                        more.iter_mut()
                            .for_each(|r| r["deleterecord"] = json!(true));
                    }
                }
                let set = json!({"domainname": zone, "dnsrecordset": {"dnsrecords": recs}});
                return call(&p.args, "updateDnsRecords", id, set).map(|_| ());
            }
            Err(format!("the account has no zone for {} ({last})", p.name))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nginr_plugin::serde_json::from_str;
    use nginr_plugin::test::{point, serve, task};
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn a_record_comes_and_goes() {
        let recs = Rc::new(RefCell::new(vec![
            json!({"id": "1", "hostname": "_acme-challenge", "type": "TXT", "destination": "other"}),
        ]));
        let open = Rc::new(RefCell::new(0));
        let (all, sessions) = (recs.clone(), open.clone());
        serve(move |r| {
            assert_eq!(r["url"], API);
            let v: Value = from_str(r["body"].as_str().unwrap()).unwrap();
            let p = &v["param"];
            assert_eq!(
                (&p["customernumber"], &p["apikey"]),
                (&json!("1"), &json!("k"))
            );
            let ok = |d: Value| {
                (
                    200,
                    json!({"status": "success", "responsedata": d}).to_string(),
                )
            };
            let no = |m| {
                (
                    200,
                    json!({"status": "error", "longmessage": m}).to_string(),
                )
            };
            match v["action"].as_str().unwrap() {
                "login" if p["apipassword"] == "pw" => {
                    *sessions.borrow_mut() += 1;
                    ok(json!({"apisessionid": "s"}))
                }
                "login" => no("wrong password"),
                _ if p["apisessionid"] != "s" => no("no session"),
                "logout" => {
                    *sessions.borrow_mut() -= 1;
                    ok(json!(""))
                }
                _ if p["domainname"] != "example.com" => no("not your domain"),
                "infoDnsZone" => ok(json!({})),
                "infoDnsRecords" => ok(json!({"dnsrecords": *all.borrow()})),
                "updateDnsRecords" => {
                    for r in p["dnsrecordset"]["dnsrecords"].as_array().unwrap() {
                        let mut a = all.borrow_mut();
                        if r["deleterecord"] == true {
                            a.retain(|x| x["id"] != r["id"]);
                        } else if let Some(x) = a.iter_mut().find(|x| x["id"] == r["id"]) {
                            *x = r.clone();
                        } else {
                            let mut r = r.clone();
                            r["id"] = json!("2");
                            a.push(r);
                        }
                    }
                    ok(json!({}))
                }
                o => panic!("{o}"),
            }
        });
        let t = task("_acme-challenge.example.com", "v", &["1", "k", "pw"]);
        let state = Netcup::present(&t).unwrap();
        assert_eq!(recs.borrow().len(), 2);
        Netcup::cleanup(&t, state).unwrap();
        assert_eq!(recs.borrow().len(), 1);
        assert_eq!(recs.borrow()[0]["destination"], "other");
        for ip in ["192.0.2.1", "192.0.2.2", "192.0.2.2"] {
            Netcup::address(&point("example.com", ip, &["1", "k", "pw"])).unwrap();
            let r = recs.borrow().last().unwrap().clone();
            assert_eq!(
                (&r["hostname"], &r["destination"]),
                (&json!("@"), &json!(ip))
            );
            assert_eq!(recs.borrow().len(), 2);
        }
        let t = task("_acme-challenge.other.org", "v", &["1", "k", "pw"]);
        assert!(Netcup::present(&t).unwrap_err().contains("no zone"));
        let t = task("_acme-challenge.example.com", "v", &["1", "k", "no"]);
        assert_eq!(Netcup::present(&t).unwrap_err(), "login: wrong password");
        assert_eq!(*open.borrow(), 0, "a session was left open");
    }
}
