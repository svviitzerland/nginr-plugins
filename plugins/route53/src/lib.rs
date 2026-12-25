//! Amazon Route 53. The key needs `ListHostedZonesByName`, `ListResourceRecordSets` and
//! `ChangeResourceRecordSets`.

use hmac::{Hmac, Mac};
use nginr_plugin::{Address, Dns, Point, Task, Value, fetch, json};
use sha2::{Digest, Sha256};

const HOST: &str = "route53.amazonaws.com";

pub struct Route53;
nginr_plugin::plugin!(Route53 {
    name: "route53",
    about: "DNS records at Amazon Route 53",
    does: [dns, address],
    hosts: ["route53.amazonaws.com"],
    args: ["access key id", "secret access key"],
    wait: 60,
});

/// Who asks, and when.
struct Who<'a> {
    args: &'a [String],
    now: u64,
}

fn who(t: &Task) -> Who<'_> {
    Who {
        args: &t.args,
        now: t.now,
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

fn hmac(key: &[u8], data: &str) -> Vec<u8> {
    let mut m = Hmac::<Sha256>::new_from_slice(key).expect("any length will do");
    m.update(data.as_bytes());
    m.finalize().into_bytes().to_vec()
}

/// `20150830T123600Z`
fn stamp(now: u64) -> String {
    let (days, s) = ((now / 86400) as i64, now % 86400);
    // from days to a date, after Howard Hinnant
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// The `Authorization` of a request, AWS Signature Version 4. `headers` are sorted.
fn sign(
    t: &Who,
    (region, service): (&str, &str),
    (method, path, query): (&str, &str, &str),
    headers: &[(&str, &str)],
    body: &str,
) -> String {
    let at = stamp(t.now);
    let lines: String = headers.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
    let names: Vec<&str> = headers.iter().map(|(k, _)| *k).collect();
    let names = names.join(";");
    let sum = hex(&Sha256::digest(body));
    let canonical = format!("{method}\n{path}\n{query}\n{lines}\n{names}\n{sum}");
    let scope = format!("{}/{region}/{service}/aws4_request", &at[..8]);
    let sum = hex(&Sha256::digest(canonical));
    let text = format!("AWS4-HMAC-SHA256\n{at}\n{scope}\n{sum}");
    let key = [&at[..8], region, service, "aws4_request"]
        .iter()
        .fold(format!("AWS4{}", t.args[1]).into_bytes(), |k, p| {
            hmac(&k, p)
        });
    let sig = hex(&hmac(&key, &text));
    let id = &t.args[0];
    format!("AWS4-HMAC-SHA256 Credential={id}/{scope}, SignedHeaders={names}, Signature={sig}")
}

fn call(t: &Who, method: &str, path: &str, query: &str, body: &str) -> Result<String, String> {
    let path = format!("/2013-04-01{path}");
    let at = stamp(t.now);
    let headers = [("host", HOST), ("x-amz-date", at.as_str())];
    let auth = sign(
        t,
        ("us-east-1", "route53"),
        (method, &path, query),
        &headers,
        body,
    );
    let url = match query {
        "" => format!("https://{HOST}{path}"),
        q => format!("https://{HOST}{path}?{q}"),
    };
    let send = [
        ("authorization", auth.as_str()),
        ("x-amz-date", at.as_str()),
        ("content-type", "application/xml"),
    ];
    let r = fetch(method, &url, &send, body)?;
    match (r.is_ok(), inside(&r.body, "Message").first()) {
        (true, _) => Ok(r.body),
        (_, Some(why)) => Err(format!("{}: {why}", r.status)),
        _ => Err(format!("the API answered {}", r.status)),
    }
}

/// What is between each `<tag>` and `</tag>`. Enough for the few answers read here.
fn inside<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    let parts = xml.split(open.as_str()).skip(1);
    parts
        .filter_map(|p| p.split(close.as_str()).next())
        .collect()
}

/// The public zone with the longest name.
fn zone(t: &Who, name: &str, zones: &[(&str, &str)]) -> Result<String, String> {
    for (zone, _) in zones {
        // in order of name, so more than one with this name come first
        let q = format!("dnsname={zone}&maxitems=10");
        let xml = call(t, "GET", "/hostedzonesbyname", &q, "")?;
        for z in inside(&xml, "HostedZone") {
            let name = inside(z, "Name").first().copied().unwrap_or("");
            let private = inside(z, "PrivateZone").first() == Some(&"true");
            if name.trim_end_matches('.') == *zone && !private {
                let id = inside(z, "Id").first().copied().unwrap_or("");
                return Ok(id.trim_start_matches("/hostedzone/").to_string());
            }
        }
    }
    Err(format!("the key sees no public zone for {name}"))
}

/// The values the name has now, and their TTL.
fn values(t: &Task, zone: &str) -> Result<(Vec<String>, String), String> {
    let q = format!("maxitems=1&name={}&type=TXT", t.name);
    let xml = call(&who(t), "GET", &format!("/hostedzone/{zone}/rrset"), &q, "")?;
    let sets = inside(&xml, "ResourceRecordSet");
    // it answers with the next one if there is none
    let same = |s: &&&str| {
        let name = inside(s, "Name").first().copied().unwrap_or("");
        name.trim_end_matches('.').eq_ignore_ascii_case(&t.name)
            && inside(s, "Type").first() == Some(&"TXT")
    };
    Ok(match sets.iter().find(same) {
        Some(s) => (
            inside(s, "Value").iter().map(|v| v.to_string()).collect(),
            inside(s, "TTL")
                .first()
                .copied()
                .unwrap_or("60")
                .to_string(),
        ),
        None => (Vec::new(), "60".into()),
    })
}

fn change(
    t: &Who,
    zone: &str,
    action: &str,
    (name, kind): (&str, &str),
    v: &[String],
    ttl: &str,
) -> Result<(), String> {
    let recs: String = v
        .iter()
        .map(|v| format!("<ResourceRecord><Value>{v}</Value></ResourceRecord>"))
        .collect();
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><ChangeResourceRecordSetsRequest xmlns=\"https://route53.amazonaws.com/doc/2013-04-01/\"><ChangeBatch><Changes><Change><Action>{action}</Action><ResourceRecordSet><Name>{name}.</Name><Type>{kind}</Type><TTL>{ttl}</TTL><ResourceRecords>{recs}</ResourceRecords></ResourceRecordSet></Change></Changes></ChangeBatch></ChangeResourceRecordSetsRequest>"
    );
    call(t, "POST", &format!("/hostedzone/{zone}/rrset/"), "", &body).map(|_| ())
}

impl Dns for Route53 {
    fn present(t: &Task) -> Result<Value, String> {
        let zone = zone(&who(t), &t.name, &t.zones())?;
        let ours = format!("\"{}\"", t.value);
        let (mut v, ttl) = values(t, &zone)?;
        if !v.contains(&ours) {
            v.push(ours);
            change(&who(t), &zone, "UPSERT", (&t.name, "TXT"), &v, &ttl)?;
        }
        Ok(json!(zone))
    }

    fn cleanup(t: &Task, state: Value) -> Result<(), String> {
        let zone = state.as_str().unwrap_or("");
        let ours = format!("\"{}\"", t.value);
        let (v, ttl) = values(t, zone)?;
        let rest: Vec<String> = v.iter().filter(|v| **v != ours).cloned().collect();
        match (rest.is_empty(), rest.len() == v.len()) {
            (_, true) => Ok(()), // gone already
            (true, _) => change(&who(t), zone, "DELETE", (&t.name, "TXT"), &v, &ttl),
            _ => change(&who(t), zone, "UPSERT", (&t.name, "TXT"), &rest, &ttl),
        }
    }
}

impl Address for Route53 {
    fn address(p: &Point) -> Result<(), String> {
        let w = Who {
            args: &p.args,
            now: p.now,
        };
        let zone = zone(&w, &p.name, &p.zones())?;
        let at = (p.name.as_str(), p.kind.as_str());
        change(&w, &zone, "UPSERT", at, std::slice::from_ref(&p.ip), "60")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nginr_plugin::test::{point, serve, task};
    use std::{cell::RefCell, rc::Rc};

    /// The example in the documentation of Signature Version 4.
    #[test]
    fn signature() {
        let t = task(
            "",
            "",
            &["AKIDEXAMPLE", "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY"],
        );
        assert_eq!(stamp(t.now), "20150830T123600Z");
        assert_eq!(stamp(1_709_210_096), "20240229T123456Z");
        let headers = [
            (
                "content-type",
                "application/x-www-form-urlencoded; charset=utf-8",
            ),
            ("host", "iam.amazonaws.com"),
            ("x-amz-date", "20150830T123600Z"),
        ];
        let q = "Action=ListUsers&Version=2010-05-08";
        let a = sign(
            &who(&t),
            ("us-east-1", "iam"),
            ("GET", "/", q),
            &headers,
            "",
        );
        let want = "5d672d79c15b13162d9279b0855cfba6789a8edb4c82c400e06b5924a6f2b5d7";
        assert!(a.ends_with(want), "{a}");
    }

    #[test]
    fn an_address() {
        serve(|r| {
            if r["method"] == "GET" {
                let z = "<HostedZone><Id>/hostedzone/Z</Id><Name>example.com.</Name><Config><PrivateZone>false</PrivateZone></Config></HostedZone>";
                return (200, z.into());
            }
            let b = r["body"].as_str().unwrap();
            let got = [
                inside(b, "Action")[0],
                inside(b, "Name")[0],
                inside(b, "Type")[0],
                inside(b, "Value")[0],
            ];
            assert_eq!(got, ["UPSERT", "example.com.", "AAAA", "2001:db8::1"]);
            (200, String::new())
        });
        Route53::address(&point("example.com", "2001:db8::1", &["ID", "secret"])).unwrap();
    }

    #[test]
    fn values_share_a_name() {
        let now = Rc::new(RefCell::new(vec!["\"other\"".to_string()]));
        let vals = now.clone();
        serve(move |r| {
            let u = r["url"].as_str().unwrap();
            let u = u
                .strip_prefix("https://route53.amazonaws.com/2013-04-01")
                .unwrap();
            assert!(
                r["headers"]["authorization"]
                    .as_str()
                    .unwrap()
                    .contains("Credential=ID/")
            );
            let set = |v: &[String]| {
                let v: String = v.iter().map(|v| format!("<Value>{v}</Value>")).collect();
                format!(
                    "<ResourceRecordSet><Name>_acme-challenge.example.com.</Name><Type>TXT</Type><TTL>300</TTL>{v}</ResourceRecordSet>"
                )
            };
            let body = if u.starts_with("/hostedzonesbyname") {
                let z = |id, n, p| {
                    format!(
                        "<HostedZone><Id>/hostedzone/{id}</Id><Name>{n}.</Name><Config><PrivateZone>{p}</PrivateZone></Config></HostedZone>"
                    )
                };
                z("P", "example.com", true)
                    + &z("Z", "example.com", false)
                    + &z("N", "next.org", false)
            } else if r["method"] == "GET" {
                assert_eq!(
                    u,
                    "/hostedzone/Z/rrset?maxitems=1&name=_acme-challenge.example.com&type=TXT"
                );
                match vals.borrow().as_slice() {
                    [] => String::new(),
                    v => set(v),
                }
            } else {
                assert_eq!(u, "/hostedzone/Z/rrset/");
                let b = r["body"].as_str().unwrap();
                assert!(b.contains("<TTL>300</TTL>"));
                let new = inside(b, "Value")
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>();
                *vals.borrow_mut() = match inside(b, "Action")[0] {
                    "UPSERT" => new,
                    "DELETE" if new == *vals.borrow() => vec![],
                    _ => return (400, "<Message>no such set</Message>".into()),
                };
                String::new()
            };
            (200, body)
        });
        let t = task("_acme-challenge.example.com", "v", &["ID", "secret"]);
        let state = Route53::present(&t).unwrap();
        assert_eq!(state, "Z");
        assert_eq!(*now.borrow(), ["\"other\"", "\"v\""]);
        Route53::cleanup(&t, state.clone()).unwrap();
        assert_eq!(*now.borrow(), ["\"other\""]);
        let last = task("_acme-challenge.example.com", "other", &["ID", "secret"]);
        Route53::cleanup(&last, state).unwrap();
        assert!(now.borrow().is_empty());
        let t = task("_acme-challenge.other.org", "v", &["ID", "secret"]);
        assert!(Route53::present(&t).unwrap_err().contains("no public zone"));
    }
}
