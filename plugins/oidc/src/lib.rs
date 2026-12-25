//! Login with OpenID Connect: Google, Microsoft Entra, Keycloak, Authentik, Authelia, Auth0
//! and others.
//!
//! The code flow with PKCE. The ID token comes straight from the provider over TLS, so its
//! signature needs no check (OpenID Connect Core, 3.1.3.7). What is kept is in the cookies
//! of the browser, signed with a key made of the client secret.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as B64};
use hmac::{Hmac, Mac};
use nginr_plugin::{Http, Request, Value, Verdict, fetch, json, serde_json};
use sha2::{Digest, Sha256};
use std::cell::RefCell;

pub struct Oidc;
nginr_plugin::plugin!(Oidc {
    name: "oidc",
    about: "Login with Google, Keycloak, Authentik and others",
    does: [http],
    hosts: [
        "{issuer}",
        "oauth2.googleapis.com",
        "openidconnect.googleapis.com",
        "graph.microsoft.com"
    ],
    args: ["issuer", "client id", "client secret"],
    options: ["allow", "hours"],
    paths: ["/.auth/*"],
});

const CALLBACK: &str = "/.auth/callback";
const LOGOUT: &str = "/.auth/logout";
/// How long a login may take.
const PATIENCE: u64 = 600;

thread_local! {
    /// What the provider says about itself, and since when we know.
    static ABOUT: RefCell<Option<(u64, Value)>> = const { RefCell::new(None) };
}

fn issuer(r: &Request) -> &str {
    r.args[0].trim_end_matches('/')
}

fn provider(r: &Request) -> Result<Value, String> {
    let known = ABOUT.with(|a| a.borrow().clone());
    if let Some((at, v)) = known
        && r.now < at + 3600
    {
        return Ok(v);
    }
    let url = format!("{}/.well-known/openid-configuration", issuer(r));
    let v = fetch("GET", &url, &[], "")?.ok()?.json();
    let is = v["issuer"].as_str().unwrap_or("");
    if is.trim_end_matches('/') != issuer(r) {
        if is.contains('{') {
            // anyone could make an account there with any address
            return Err("use the issuer with the id of your own tenant, not `common`".into());
        }
        return Err(format!(
            "the provider calls itself '{is}', use that as the issuer"
        ));
    }
    for k in ["authorization_endpoint", "token_endpoint"] {
        if !v[k].as_str().is_some_and(|u| u.starts_with("https://")) {
            return Err(format!("the provider has no {k}"));
        }
    }
    ABOUT.with(|a| *a.borrow_mut() = Some((r.now, v.clone())));
    Ok(v)
}

/// What only we can make. `kind` keeps one sort from being taken for another.
fn mac(r: &Request, kind: &str, data: &str) -> Hmac<Sha256> {
    let mut m = Hmac::<Sha256>::new_from_slice(r.args[2].as_bytes()).expect("any length will do");
    // the lengths keep the parts apart
    for part in [
        kind,
        issuer(r),
        &r.args[1],
        &r.host.to_ascii_lowercase(),
        data,
    ] {
        m.update(&(part.len() as u64).to_be_bytes());
        m.update(part.as_bytes());
    }
    m
}

fn seal(r: &Request, kind: &str, v: &Value) -> String {
    let data = B64.encode(v.to_string());
    let sig = mac(r, kind, &data).finalize().into_bytes();
    format!("{data}.{}", B64.encode(sig))
}

/// What we sealed, if it is not too old.
fn open(r: &Request, kind: &str, s: &str) -> Option<Value> {
    let (data, sig) = s.split_once('.')?;
    let sig = B64.decode(sig).ok()?;
    mac(r, kind, data).verify_slice(&sig).ok()?;
    let v: Value = serde_json::from_slice(&B64.decode(data).ok()?).ok()?;
    (v["until"].as_u64()? > r.now).then_some(v)
}

fn cookie_name(r: &Request, kind: &str) -> String {
    // with this prefix a browser takes it only from this very host
    let prefix = if r.scheme == "https" { "__Host-" } else { "" };
    format!("{prefix}nginr-{kind}")
}

fn cookie(r: &Request, kind: &str, value: &str, age: u64) -> (String, String) {
    let secure = if r.scheme == "https" { "; Secure" } else { "" };
    let name = cookie_name(r, kind);
    let v = format!("{name}={value}; Path=/; Max-Age={age}; HttpOnly; SameSite=Lax{secure}");
    ("set-cookie".into(), v)
}

fn sealed_cookie(r: &Request, kind: &str) -> Option<Value> {
    let name = cookie_name(r, kind);
    let mut all = r.cookies().filter(|(n, _)| *n == name);
    all.find_map(|(_, v)| open(r, kind, v))
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out += &format!("%{b:02X}"),
        }
    }
    out
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let hex = |r: std::ops::Range<usize>| u8::from_str_radix(s.get(r)?, 16).ok();
        match b[i] {
            b'%' if let Some(v) = hex(i + 1..i + 3) => {
                out.push(v);
                i += 2;
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn form(fields: &[(&str, &str)]) -> String {
    let all: Vec<String> = fields
        .iter()
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect();
    all.join("&")
}

fn param(query: &str, name: &str) -> Option<String> {
    let mut all = query.split('&').filter_map(|p| p.split_once('='));
    all.find(|(k, _)| *k == name).map(|(_, v)| decode(v))
}

fn page(status: u16, text: &str) -> Verdict {
    let text = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    Verdict::Answer {
        status,
        headers: vec![
            ("content-type".into(), "text/html; charset=utf-8".into()),
            ("cache-control".into(), "no-store".into()),
        ],
        body: format!(
            "<!DOCTYPE html><meta name=viewport content=\"width=device-width\"><title>Login</title><body style=\"font:16px system-ui;max-width:30rem;margin:4rem auto;padding:0 1rem\"><p>{text}</p><p><a href=\"/\">Try again</a> or <a href=\"{LOGOUT}\">log out</a></p>"
        ),
    }
}

fn go(to: String, cookies: Vec<(String, String)>) -> Verdict {
    let mut headers = vec![
        ("location".into(), to),
        ("cache-control".into(), "no-store".into()),
    ];
    headers.extend(cookies);
    Verdict::Answer {
        status: 302,
        headers,
        body: String::new(),
    }
}

fn allowed(r: &Request, email: &str) -> bool {
    let email = email.to_ascii_lowercase();
    r.option("allow").iter().any(|a| {
        let a = a.to_ascii_lowercase();
        match a.strip_prefix('*') {
            Some("") => true,
            // `*@example.com`, see `check`
            Some(domain) => email.strip_suffix(domain).is_some_and(|n| !n.is_empty()),
            None => a == email,
        }
    })
}

/// Off to the provider.
fn login(r: &Request) -> Result<Verdict, String> {
    let about = provider(r)?;
    if r.random.len() < 64 {
        return Err("no random numbers".into());
    }
    let secret = |what: &str| B64.encode(Sha256::digest(format!("{what}:{}", r.random)));
    let (state, nonce, verifier) = (secret("state"), secret("nonce"), secret("verifier"));
    let query = if r.query.is_empty() { "" } else { "?" };
    let mut back = format!("{}{query}{}", r.path, r.query);
    if back.len() > 1500 {
        back = "/".into();
    }
    let kept = json!({"state": state, "nonce": nonce, "verifier": verifier, "back": back, "until": r.now + PATIENCE});
    let ask = form(&[
        ("response_type", "code"),
        ("client_id", &r.args[1]),
        (
            "redirect_uri",
            &format!("{}://{}{CALLBACK}", r.scheme, r.host),
        ),
        ("scope", "openid email"),
        ("state", &state),
        ("nonce", &nonce),
        ("code_challenge", &B64.encode(Sha256::digest(&verifier))),
        ("code_challenge_method", "S256"),
    ]);
    let to = about["authorization_endpoint"].as_str().unwrap_or("");
    let sep = if to.contains('?') { '&' } else { '?' };
    let kept = cookie(r, "login", &seal(r, "login", &kept), PATIENCE);
    Ok(go(format!("{to}{sep}{ask}"), vec![kept]))
}

/// The claims of the token the provider gives for `code`.
fn claims(r: &Request, about: &Value, code: &str, kept: &Value) -> Result<Value, String> {
    let back = format!("{}://{}{CALLBACK}", r.scheme, r.host);
    let mut fields = vec![
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", back.as_str()),
        ("code_verifier", kept["verifier"].as_str().unwrap_or("")),
    ];
    let mut headers = vec![("content-type", "application/x-www-form-urlencoded")];
    let how = about["token_endpoint_auth_methods_supported"].as_array();
    let post = how.is_some_and(|a| a.iter().any(|m| m == "client_secret_post"));
    let basic = STANDARD.encode(format!("{}:{}", encode(&r.args[1]), encode(&r.args[2])));
    let basic = format!("Basic {basic}");
    match post {
        true => fields.extend([
            ("client_id", r.args[1].as_str()),
            ("client_secret", &r.args[2]),
        ]),
        false => headers.push(("authorization", &basic)),
    }
    let url = about["token_endpoint"].as_str().unwrap_or("");
    let a = fetch("POST", url, &headers, &form(&fields))?;
    let v = a.json();
    if !a.is_ok() {
        let why = v["error_description"].as_str().or(v["error"].as_str());
        return Err(format!(
            "the provider answered {}: {}",
            a.status,
            why.unwrap_or("")
        ));
    }
    let token = v["id_token"]
        .as_str()
        .ok_or("the provider sent no ID token")?;
    let body = token
        .split('.')
        .nth(1)
        .and_then(|p| B64.decode(p.trim_end_matches('=')).ok());
    let mut c: Value = body
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or("the ID token is not valid")?;
    let id = r.args[1].as_str();
    let aud = match &c["aud"] {
        Value::Array(a) => a.iter().any(|x| x == id) && (a.len() == 1 || c["azp"] == id),
        a => a == id,
    };
    if !aud || c["iss"] != about["issuer"] || c["nonce"] != kept["nonce"] {
        return Err("the ID token is not for this login".into());
    }
    if c["exp"].as_f64().unwrap_or(0.0) as u64 <= r.now {
        return Err("the ID token has expired. Is the clock of this machine right?".into());
    }
    if c["email"].is_null()
        && let (Some(url), Some(t)) = (
            about["userinfo_endpoint"].as_str(),
            v["access_token"].as_str(),
        )
    {
        let auth = format!("Bearer {t}");
        let u = fetch("GET", url, &[("authorization", &auth)], "")?
            .ok()?
            .json();
        if u["sub"].is_null() || u["sub"] != c["sub"] {
            return Err("the provider answered about someone else".into());
        }
        c["email"] = u["email"].clone();
        c["email_verified"] = u["email_verified"].clone();
    }
    Ok(c)
}

/// Back from the provider.
fn callback(r: &Request) -> Result<Verdict, String> {
    if let Some(e) = param(&r.query, "error") {
        let more = param(&r.query, "error_description").unwrap_or_default();
        return Ok(page(403, &format!("The login was refused: {e} {more}")));
    }
    let kept = sealed_cookie(r, "login");
    let (Some(kept), Some(code)) = (kept, param(&r.query, "code")) else {
        return Ok(page(
            400,
            "This login took too long or was started elsewhere.",
        ));
    };
    if param(&r.query, "state").as_deref() != kept["state"].as_str() {
        return Ok(page(400, "This login was started in another tab."));
    }
    let c = claims(r, &provider(r)?, &code, &kept)?;
    let email = c["email"].as_str().unwrap_or("");
    if email.is_empty() || !email.bytes().all(|b| b.is_ascii_graphic()) {
        return Ok(page(
            403,
            "The provider did not say what your email address is.",
        ));
    }
    if c["email_verified"] == false || c["email_verified"] == "false" {
        return Ok(page(
            403,
            "The provider has not verified your email address.",
        ));
    }
    if !allowed(r, email) {
        return Ok(page(403, &format!("{email} has no access here.")));
    }
    let hours = r
        .option("hours")
        .first()
        .and_then(|h| h.parse().ok())
        .unwrap_or(24);
    let age = hours * 3600;
    let session = seal(r, "session", &json!({"email": email, "until": r.now + age}));
    let done = vec![
        cookie(r, "session", &session, age),
        cookie(r, "login", "", 0),
    ];
    // with the host in front, `//evil.net` stays a path
    let back = kept["back"].as_str().unwrap_or("/");
    Ok(go(format!("{}://{}{back}", r.scheme, r.host), done))
}

impl Http for Oidc {
    fn check(r: &Request) -> Result<(), String> {
        let allow = r.option("allow");
        if allow.is_empty() {
            return Err("say who may log in, such as `allow *@example.com`. `allow *` is everyone with an account there".into());
        }
        for a in allow {
            let ok = match a.strip_prefix('*') {
                Some("") => true,
                Some(d) => d.starts_with('@') && d.len() > 1 && !d.contains('*'),
                None => a.contains('@') && !a.contains('*'),
            };
            if !ok {
                return Err(format!(
                    "allow takes me@example.com, *@example.com or *, not '{a}'"
                ));
            }
        }
        match r.option("hours") {
            [] => Ok(()),
            [h] if h.parse().is_ok_and(|h: u64| (1..=8760).contains(&h)) => Ok(()),
            _ => Err("hours takes a number, how long a login is good for".into()),
        }
    }

    fn request(r: &Request) -> Result<Verdict, String> {
        match r.path.as_str() {
            CALLBACK => return callback(r),
            LOGOUT => {
                let mut v = page(200, "You are logged out here.");
                if let Verdict::Answer { headers, .. } = &mut v {
                    headers.push(cookie(r, "session", "", 0));
                }
                return Ok(v);
            }
            _ => {}
        }
        let session = sealed_cookie(r, "session");
        let email = session.as_ref().and_then(|s| s["email"].as_str());
        let Some(email) = email else {
            let visit = match r.header("sec-fetch-mode") {
                "" => r.header("accept").contains("text/html"),
                m => m == "navigate",
            };
            return match r.method == "GET" && visit {
                true => login(r),
                // a script can not follow to a login page
                false => Ok(page(401, "Please log in first.")),
            };
        };
        // asked each time, so that a change of the config counts at once
        if !allowed(r, email) {
            return Ok(page(403, &format!("{email} has no access here.")));
        }
        // the app has no use for our cookies
        let ours = [cookie_name(r, "session"), cookie_name(r, "login")];
        let rest = r.cookies().filter(|(n, _)| !ours.iter().any(|o| o == n));
        let rest: Vec<String> = rest.map(|(n, v)| format!("{n}={v}")).collect();
        let mut set = vec![("x-auth-email".to_string(), email.to_string())];
        if !rest.is_empty() {
            set.push(("cookie".into(), rest.join("; ")));
        }
        let remove = vec!["cookie".into(), "x-auth-email".into()];
        Ok(Verdict::Pass { set, remove })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nginr_plugin::test::serve;

    const NOW: u64 = 1_700_000_000;

    fn req(path: &str, query: &str, cookie: &str) -> Request {
        Request {
            method: "GET".into(),
            scheme: "https".into(),
            host: "app.example.com".into(),
            path: path.into(),
            query: query.into(),
            headers: [("accept", "text/html"), ("cookie", cookie)]
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .into(),
            args: ["https://id.example.com", "me", "s3cret"]
                .map(String::from)
                .into(),
            options: [("allow".to_string(), vec!["*@Example.com".to_string()])].into(),
            now: NOW,
            random: "ab".repeat(32),
            ..Default::default()
        }
    }

    fn answer(v: Verdict) -> (u16, String, Vec<String>) {
        let Verdict::Answer {
            status, headers, ..
        } = v
        else {
            panic!("it passed");
        };
        let all = |n: &str| {
            let h = headers.iter().filter(|(k, _)| k == n);
            h.map(|(_, v)| v.clone()).collect::<Vec<_>>()
        };
        (status, all("location").concat(), all("set-cookie"))
    }

    fn pair(cookie: &str) -> String {
        cookie.split(';').next().unwrap().to_string()
    }

    /// Go through a login where the provider answers with `change`d claims.
    fn round(change: impl Fn(&mut Value) + Clone + 'static) -> Result<Verdict, String> {
        ABOUT.with(|a| *a.borrow_mut() = None);
        let nonce = std::rc::Rc::new(RefCell::new(String::new()));
        let n = nonce.clone();
        serve(move |r| {
            let u = r["url"].as_str().unwrap();
            if u.ends_with("openid-configuration") {
                let v = json!({"issuer": "https://id.example.com", "authorization_endpoint": "https://id.example.com/auth", "token_endpoint": "https://id.example.com/token", "userinfo_endpoint": "https://id.example.com/me"});
                return (200, v.to_string());
            }
            if u.ends_with("/me") {
                return (
                    200,
                    json!({"sub": "1", "email": "info@example.com"}).to_string(),
                );
            }
            let body = r["body"].as_str().unwrap();
            assert!(body.contains("code=c%2F1") && body.contains("code_verifier="));
            assert_eq!(r["headers"]["authorization"], "Basic bWU6czNjcmV0");
            let mut c = json!({"iss": "https://id.example.com", "aud": "me", "sub": "1", "exp": NOW + 60, "nonce": *n.borrow(), "email": "a@example.com", "email_verified": true});
            change(&mut c);
            let t = format!("x.{}.y", B64.encode(c.to_string()));
            (200, json!({"id_token": t, "access_token": "t"}).to_string())
        });
        let (status, to, cookies) = answer(Oidc::request(&req("//evil.net/a", "b=c", ""))?);
        assert_eq!(status, 302);
        let (at, query) = to.split_once('?').unwrap();
        assert_eq!(at, "https://id.example.com/auth");
        let get = |k| param(query, k).unwrap();
        assert_eq!(
            get("redirect_uri"),
            "https://app.example.com/.auth/callback"
        );
        *nonce.borrow_mut() = get("nonce");
        assert!(cookies[0].starts_with("__Host-nginr-login=") && cookies[0].contains("Secure"));
        let q = format!("code=c%2F1&state={}", get("state"));
        Oidc::request(&req(CALLBACK, &q, &pair(&cookies[0])))
    }

    #[test]
    fn a_login() {
        let (status, to, cookies) = answer(round(|_| {}).unwrap());
        assert_eq!(
            (status, to.as_str()),
            (302, "https://app.example.com//evil.net/a?b=c")
        );
        let session = pair(&cookies[0]);
        let mut r = req("/", "", &format!("x=1; {session}"));
        r.headers
            .insert("x-auth-email".into(), "root@example.com".into());
        let pass = Verdict::Pass {
            set: vec![
                ("x-auth-email".into(), "a@example.com".into()),
                ("cookie".into(), "x=1".into()),
            ],
            remove: vec!["cookie".into(), "x-auth-email".into()],
        };
        assert_eq!(Oidc::request(&r).unwrap(), pass);
        // taken off the list
        r.options
            .insert("allow".into(), vec!["b@example.com".into()]);
        assert_eq!(answer(Oidc::request(&r).unwrap()).0, 403);
        // too old, for another host, another secret, or changed
        for f in [
            (|r| r.now += 24 * 3600) as fn(&mut Request),
            |r| r.host = "other.example.com".into(),
            |r| r.args[2] = "other".into(),
            |r| {
                let c = r.headers.get_mut("cookie").unwrap();
                *c = c.replace("session=e", "session=f");
            },
            // one of our cookies in the place of another
            |r| {
                let c = r.headers.get_mut("cookie").unwrap();
                *c = c.replace("nginr-session", "nginr-login");
            },
        ] {
            let mut r = req("/", "", &session);
            f(&mut r);
            assert_eq!(answer(Oidc::request(&r).unwrap()).0, 302);
        }
        // the login cookie is no session
        let (_, _, c) = answer(Oidc::request(&req("/", "", "")).unwrap());
        let c = pair(&c[0]).replace("nginr-login", "nginr-session");
        assert_eq!(answer(Oidc::request(&req("/", "", &c)).unwrap()).0, 302);
    }

    #[test]
    fn tokens_that_are_not_ours() {
        for f in [
            (|c| c["aud"] = json!("other")) as fn(&mut Value),
            |c| c["aud"] = json!(["me", "other"]),
            |c| c["iss"] = json!("https://evil.net"),
            |c| c["nonce"] = json!("x"),
            |c| c["nonce"] = Value::Null,
            |c| c["exp"] = json!(NOW),
        ] {
            assert!(round(f).is_err());
        }
        for f in [
            (|c| c["email"] = json!("a@evil.net")) as fn(&mut Value),
            |c| c["email"] = json!("a@example.com.evil.net"),
            |c| c["email"] = json!("@example.com"),
            |c| c["email"] = json!("a\r\nb@example.com"),
            |c| c["email_verified"] = json!(false),
        ] {
            assert_eq!(answer(round(f).unwrap()).0, 403);
        }
        // the address is only in the other place
        let (status, ..) = answer(round(|c| c["email"] = Value::Null).unwrap());
        assert_eq!(status, 302);
    }

    #[test]
    fn a_callback_from_nowhere() {
        let q = "code=x&state=y";
        assert_eq!(answer(Oidc::request(&req(CALLBACK, q, "")).unwrap()).0, 400);
        let mut r = req("/api", "", "");
        r.headers.insert("sec-fetch-mode".into(), "cors".into());
        assert_eq!(answer(Oidc::request(&r).unwrap()).0, 401);
        let e = Oidc::request(&req(CALLBACK, "error=%3Cscript%3E", "")).unwrap();
        let Verdict::Answer { body, .. } = e else {
            panic!()
        };
        assert!(!body.contains("<script>"));
    }

    #[test]
    fn the_config_is_checked() {
        let with = |k: &str, v: &[&str]| {
            let mut r = req("", "", "");
            r.options
                .insert(k.into(), v.iter().map(|s| s.to_string()).collect());
            Oidc::check(&r)
        };
        assert!(with("allow", &["*@example.com", "me@example.org"]).is_ok());
        assert!(with("allow", &["*"]).is_ok() && with("hours", &["8"]).is_ok());
        for bad in [
            &[][..],
            &["example.com"],
            &["*example.com"],
            &["*@"],
            &["a*@b.c"],
        ] {
            assert!(with("allow", bad).is_err(), "{bad:?}");
        }
        assert!(with("hours", &["0"]).is_err() && with("hours", &["1d"]).is_err());
    }
}
