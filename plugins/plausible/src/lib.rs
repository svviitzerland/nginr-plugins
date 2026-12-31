//! Tells Plausible about pages that were opened, without a script in them.
//! See https://plausible.io/docs/events-api

use nginr_plugin::{After, Visit, fetch, json};

pub struct Plausible;
nginr_plugin::plugin!(Plausible {
    name: "plausible",
    about: "Counts visitors with Plausible, without a script in the pages",
    does: [after],
    hosts: ["{address}"],
    args: ["address", "site"],
});

/// Did a person open a page here? Everything else, such as pictures, is not counted.
fn is_page(v: &Visit) -> bool {
    let r = &v.request;
    // newer browsers say what they want it for
    let dest = r.header("sec-fetch-dest");
    let ahead = [r.header("sec-purpose"), r.header("purpose")];
    if r.method != "GET"
        || !["", "document"].contains(&dest)
        || ahead.iter().any(|p| p.contains("prefetch"))
    {
        return false;
    }
    match v.status {
        200..300 => v.header("content-type").starts_with("text/html"),
        // the browser has it already. It does not say what it is
        304 => dest == "document",
        _ => false,
    }
}

/// The parts of a query that say where a visitor came from. The rest stays here, there may
/// be a password reset or a search in it.
fn campaign(query: &str) -> String {
    let known = |p: &&str| {
        let k = p.split('=').next().unwrap_or("");
        k.starts_with("utm_") || ["ref", "source"].contains(&k)
    };
    let all: Vec<&str> = query.split('&').filter(known).collect();
    match all.is_empty() {
        true => String::new(),
        false => format!("?{}", all.join("&")),
    }
}

impl After for Plausible {
    fn after(v: &Visit) -> Result<(), String> {
        let r = &v.request;
        let agent = r.header("user-agent");
        if !is_page(v) || agent.is_empty() {
            return Ok(());
        }
        let [address, site] = r.args.as_slice() else {
            return Err("it needs an address and a site".into());
        };
        let from = r.header("referer").split('?').next().unwrap_or("");
        let body = json!({
            "name": "pageview",
            "domain": site,
            "url": format!("{}://{}{}{}", r.scheme, r.host, r.path, campaign(&r.query)),
            "referrer": from,
        });
        let headers = [
            ("content-type", "application/json"),
            ("user-agent", agent),
            ("x-forwarded-for", &r.client),
        ];
        let to = format!("{}/api/event", address.trim_end_matches('/'));
        fetch("POST", &to, &headers, &body.to_string())?.ok()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nginr_plugin::{Value, serde_json, test};
    use std::{cell::RefCell, rc::Rc};

    fn sent(change: impl Fn(&mut Visit)) -> Vec<Value> {
        let mut v = Visit {
            status: 200,
            ..Default::default()
        };
        let r = &mut v.request;
        r.method = "GET".into();
        r.scheme = "https".into();
        r.host = "example.com".into();
        r.path = "/a".into();
        r.client = "192.0.2.7".into();
        r.args = vec!["https://plausible.io/".into(), "example.com".into()];
        r.headers.insert("user-agent".into(), "Firefox".into());
        let html = "text/html; charset=utf-8".to_string();
        v.headers.insert("content-type".into(), html);
        change(&mut v);
        let all = Rc::new(RefCell::new(Vec::new()));
        let log = all.clone();
        test::serve(move |r| {
            log.borrow_mut().push(r.clone());
            (202, "ok".into())
        });
        Plausible::after(&v).unwrap();
        all.take()
    }
    fn ask(v: &mut Visit, k: &str, val: &str) {
        v.request.headers.insert(k.into(), val.into());
    }

    #[test]
    fn a_page() {
        let all = sent(|v| {
            v.request.query = "token=secret&utm_source=mail".into();
            ask(v, "referer", "https://news.example.org/x?q=private");
        });
        assert_eq!(all[0]["url"], "https://plausible.io/api/event");
        assert_eq!(all[0]["headers"]["x-forwarded-for"], "192.0.2.7");
        assert_eq!(all[0]["headers"]["user-agent"], "Firefox");
        let b: Value = serde_json::from_str(all[0]["body"].as_str().unwrap()).unwrap();
        assert_eq!(
            b,
            json!({"name": "pageview", "domain": "example.com",
                "url": "https://example.com/a?utm_source=mail",
                "referrer": "https://news.example.org/x"})
        );
    }

    #[test]
    fn what_counts() {
        assert_eq!(sent(|v| ask(v, "sec-fetch-dest", "document")).len(), 1);
        let again = |v: &mut Visit| {
            v.status = 304;
            v.headers.clear();
        };
        assert!(sent(again).is_empty());
        let seen = sent(|v| {
            again(v);
            ask(v, "sec-fetch-dest", "document");
        });
        assert_eq!(seen.len(), 1);
        assert!(sent(|v| v.status = 404).is_empty());
        assert!(sent(|v| v.request.method = "POST".into()).is_empty());
        assert!(sent(|v| ask(v, "sec-fetch-dest", "iframe")).is_empty());
        assert!(sent(|v| ask(v, "sec-purpose", "prefetch;prerender")).is_empty());
        let picture = |v: &mut Visit| {
            v.headers.insert("content-type".into(), "image/png".into());
        };
        assert!(sent(picture).is_empty());
    }
}
