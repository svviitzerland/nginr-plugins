//! DuckDNS. It has one TXT value for a name and all below it, so a certificate for
//! `me.duckdns.org` and one for `*.me.duckdns.org` can not be made at the same time. nginr
//! tries the one that failed again.

use nginr_plugin::{Address, Dns, Point, Task, Value, fetch};

pub struct DuckDns;
nginr_plugin::plugin!(DuckDns {
    name: "duckdns",
    about: "Names under duckdns.org",
    does: [dns, address],
    hosts: ["www.duckdns.org"],
    args: ["token"],
    wait: 30,
});

fn update(name: &str, token: &str, what: &str) -> Result<(), String> {
    let ours = name.strip_suffix(".duckdns.org");
    let ours = ours.ok_or_else(|| format!("{name} is not under duckdns.org"))?;
    let ours = ours.rsplit('.').next().unwrap_or("");
    let url = format!("https://www.duckdns.org/update?domains={ours}&token={token}&{what}");
    let r = fetch("GET", &url, &[], "")?.ok()?;
    match r.body.trim().starts_with("OK") {
        true => Ok(()),
        false => Err(format!("{ours} was refused, the token may be wrong")),
    }
}

impl Dns for DuckDns {
    fn present(t: &Task) -> Result<Value, String> {
        update(&t.name, &t.args[0], &format!("txt={}", t.value)).map(|_| Value::Null)
    }
    fn cleanup(t: &Task, _: Value) -> Result<(), String> {
        update(&t.name, &t.args[0], "txt=&clear=true")
    }
}

impl Address for DuckDns {
    fn address(p: &Point) -> Result<(), String> {
        update(&p.name, &p.args[0], &format!("ip={}", p.ip))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nginr_plugin::test::{point, serve, task};
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn updates() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        serve(move |r| {
            let u = r["url"].as_str().unwrap().to_string();
            let ok = u.contains("token=tok&");
            log.borrow_mut().push(u);
            (200, if ok { "OK" } else { "KO" }.into())
        });
        let t = task("_acme-challenge.a.me.duckdns.org", "v", &["tok"]);
        DuckDns::present(&t).unwrap();
        DuckDns::cleanup(&t, Value::Null).unwrap();
        DuckDns::address(&point("me.duckdns.org", "192.0.2.1", &["tok"])).unwrap();
        let want = ["txt=v", "txt=&clear=true", "ip=192.0.2.1"]
            .map(|w| format!("https://www.duckdns.org/update?domains=me&token=tok&{w}"));
        assert_eq!(*seen.borrow(), want);
        assert!(DuckDns::present(&task("_acme-challenge.me.duckdns.org", "v", &["no"])).is_err());
        assert!(DuckDns::present(&task("_acme-challenge.example.com", "v", &["tok"])).is_err());
    }
}
