//! Write a plugin for nginr. Experimental, the interface may still change.
//!
//! A plugin does one or more things, each a trait.
//!
//! | `does` | Trait | In the Nginrfile |
//! |---|---|---|
//! | `dns` | [`Dns`] | `tls { dns example <api token> }` |
//! | `address` | [`Address`] | `dynamic_dns example <api token>` |
//! | `addresses` | [`Addresses`] | `trusted_proxies example`, `deny example` |
//! | `http` | [`Http`] | `plugin example <arguments> { <options> }` |
//! | `after` | [`After`] | the same, but it hears of a request once it is answered |
//!
//! ```
//! use nginr_plugin::{Addresses, fetch};
//!
//! pub struct Example;
//! nginr_plugin::plugin!(Example {
//!     name: "example",
//!     about: "Addresses of Example",
//!     does: [addresses],
//!     hosts: ["www.example.com"],
//! });
//!
//! impl Addresses for Example {
//!     fn addresses() -> Result<Vec<String>, String> {
//!         let r = fetch("GET", "https://www.example.com/ips.txt", &[], "")?.ok()?;
//!         Ok(r.body.lines().map(str::to_string).collect())
//!     }
//! }
//! ```
//!
//! A plugin can only reach its `hosts`, over HTTPS. `{issuer}` in there is the host in the
//! argument named `issuer`. Everything else is closed to it. An `http` plugin that needs
//! `paths` of its own gets them even if a matcher sends it only some requests.

pub use serde_json::{self, Value, json};
use std::collections::BTreeMap;

/// The TXT record to set.
#[derive(Debug, Clone)]
pub struct Task {
    /// Such as `_acme-challenge.example.com`, without a dot at the end.
    pub name: String,
    pub value: String,
    /// What the user wrote in the config, as many as `args` names.
    pub args: Vec<String>,
    /// Seconds since 1970. A plugin has no clock.
    pub now: u64,
}

impl Task {
    /// The zones the name may be in, the longest first, each with the rest of the name.
    pub fn zones(&self) -> Vec<(&str, &str)> {
        let dots = self.name.match_indices('.');
        let cut = dots.map(|(i, _)| (&self.name[i + 1..], &self.name[..i]));
        cut.filter(|(zone, _)| zone.contains('.')).collect()
    }
}

/// Where a name should point.
#[derive(Debug, Clone)]
pub struct Point {
    /// Such as `home.example.com`, or `*.example.com`.
    pub name: String,
    pub ip: String,
    /// `A` or `AAAA`
    pub kind: String,
    pub args: Vec<String>,
    pub now: u64,
}

impl Point {
    /// The zones the name may be in, the longest first, each with the rest of the name. The
    /// first one is the name itself with an empty rest.
    pub fn zones(&self) -> Vec<(&str, &str)> {
        let dots = self.name.match_indices('.');
        let cut = dots.map(|(i, _)| (&self.name[i + 1..], &self.name[..i]));
        let all = std::iter::once((self.name.as_str(), "")).chain(cut);
        all.filter(|(zone, _)| zone.contains('.') && !zone.starts_with('*'))
            .collect()
    }
}

/// What a client asks for. The body stays with nginr.
#[derive(Debug, Clone, Default)]
pub struct Request {
    pub method: String,
    pub scheme: String,
    pub host: String,
    pub path: String,
    pub query: String,
    /// The address of the client, also behind a trusted proxy.
    pub client: String,
    /// Names in lower case. More than one value is joined by a comma.
    pub headers: BTreeMap<String, String>,
    pub args: Vec<String>,
    /// What is written in the braces, by name. More than one line with a name is one list.
    pub options: BTreeMap<String, Vec<String>>,
    pub now: u64,
    /// 32 random bytes in hex, new for each request.
    pub random: String,
}

impl Request {
    pub fn header(&self, name: &str) -> &str {
        self.headers.get(name).map_or("", String::as_str)
    }
    pub fn option(&self, name: &str) -> &[String] {
        self.options.get(name).map_or(&[], Vec::as_slice)
    }
    /// `(name, value)` of each cookie.
    pub fn cookies(&self) -> impl Iterator<Item = (&str, &str)> {
        let all = self.header("cookie").split(';');
        all.filter_map(|c| c.trim().split_once('='))
    }
}

/// What becomes of a request.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// Goes on, with these headers set and these removed first.
    Pass {
        set: Vec<(String, String)>,
        remove: Vec<String>,
    },
    Answer {
        status: u16,
        headers: Vec<(String, String)>,
        body: String,
    },
}

impl Verdict {
    pub fn pass() -> Verdict {
        Verdict::Pass {
            set: Vec::new(),
            remove: Vec::new(),
        }
    }

    fn json(self) -> Value {
        let group = |h: Vec<(String, String)>| {
            let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (k, v) in h {
                out.entry(k).or_default().push(v);
            }
            out
        };
        match self {
            Verdict::Pass { set, remove } => json!({"set": group(set), "remove": remove}),
            Verdict::Answer {
                status,
                headers,
                body,
            } => json!({"status": status, "headers": group(headers), "body": body}),
        }
    }
}

/// TXT records, for certificates.
pub trait Dns {
    /// Add the record and leave others with the same name alone: a certificate for a name
    /// and one for its wildcard use the same one. What it returns is given to `cleanup`.
    fn present(task: &Task) -> Result<Value, String>;
    fn cleanup(task: &Task, state: Value) -> Result<(), String>;
}

/// Point a name somewhere, and nowhere else of that kind. Leaves other kinds alone.
pub trait Address {
    fn address(point: &Point) -> Result<(), String>;
}

/// A list of networks, asked for twice a day.
pub trait Addresses {
    fn addresses() -> Result<Vec<String>, String>;
}

/// Look at requests. Asked for each one, so be quick. Statics keep what they hold for a
/// while, but there is more than one copy of the plugin.
pub trait Http {
    /// Asked once with only `args` and `options` when the config is loaded. An error is
    /// shown to whoever wrote it. `fetch` does not work yet.
    fn check(_config: &Request) -> Result<(), String> {
        Ok(())
    }
    /// An error keeps the client out and ends up in the log.
    fn request(request: &Request) -> Result<Verdict, String>;
}

/// A request and the answer it got, without the bodies.
#[derive(Debug, Clone, Default)]
pub struct Visit {
    pub request: Request,
    pub status: u16,
    /// Of the answer. Names in lower case.
    pub headers: BTreeMap<String, String>,
}

impl Visit {
    /// A header of the answer.
    pub fn header(&self, name: &str) -> &str {
        self.headers.get(name).map_or("", String::as_str)
    }
}

/// Hear of requests once they are answered, to count or report them. The client does not
/// wait for it and gets the same answer whatever happens here. If there is more to tell
/// than gets done, some are left out.
pub trait After {
    /// An error ends up in the log.
    fn after(visit: &Visit) -> Result<(), String>;
}

#[derive(Debug, Clone)]
pub struct Answer {
    pub status: u16,
    pub body: String,
}

impl Answer {
    pub fn is_ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
    /// `Value::Null` if it is no JSON.
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_default()
    }
    /// An error for any status but 2xx.
    pub fn ok(self) -> Result<Answer, String> {
        match self.is_ok() {
            true => Ok(self),
            false => Err(format!("the API answered {}", self.status)),
        }
    }
}

/// Ask nginr for a request. Redirects are not followed.
pub fn fetch(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Result<Answer, String> {
    let headers: serde_json::Map<String, Value> = headers
        .iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect();
    let v = host(json!({"method": method, "url": url, "headers": headers, "body": body}));
    match v["err"].as_str() {
        Some(e) => Err(e.into()),
        None => Ok(Answer {
            status: v["status"].as_u64().unwrap_or(0) as u16,
            body: v["body"].as_str().unwrap_or("").into(),
        }),
    }
}

#[cfg(target_arch = "wasm32")]
fn host(req: Value) -> Value {
    #[link(wasm_import_module = "nginr")]
    unsafe extern "C" {
        fn fetch(ptr: *const u8, len: usize) -> u64;
    }
    let req = req.to_string();
    // SAFETY: nginr reads the string and puts its answer into memory it got from `alloc`.
    let answer = unsafe { wasm::take(fetch(req.as_ptr(), req.len())) };
    serde_json::from_slice(&answer).unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn host(req: Value) -> Value {
    test::ask(&req)
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub mod wasm {
    use super::*;

    #[unsafe(no_mangle)]
    extern "C" fn alloc(len: usize) -> *mut u8 {
        Box::leak(vec![0u8; len].into_boxed_slice()).as_mut_ptr()
    }

    /// # Safety
    /// `at` has to name memory from `alloc`, all of it, that nobody else owns.
    pub unsafe fn take(at: u64) -> Vec<u8> {
        let (ptr, len) = ((at >> 32) as usize as *mut u8, at as u32 as usize);
        unsafe { Vec::from_raw_parts(ptr, len, len) }
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn free(ptr: usize, len: usize) {
        drop(unsafe { take((ptr as u64) << 32 | len as u64) });
    }

    /// # Safety
    /// As for [`take`].
    pub unsafe fn call(ptr: usize, len: usize, f: fn(Value) -> Result<Value, String>) -> u64 {
        let input = unsafe { take((ptr as u64) << 32 | len as u64) };
        let out = match f(serde_json::from_slice(&input).unwrap_or_default()) {
            Ok(v) => json!({"ok": v}),
            Err(e) => json!({"err": e}),
        };
        let out = Box::leak(out.to_string().into_bytes().into_boxed_slice());
        (out.as_ptr() as u64) << 32 | out.len() as u64
    }
}

/// From what nginr sends to the traits and back.
#[doc(hidden)]
pub mod glue {
    use super::*;

    fn text(v: &Value) -> String {
        v.as_str().unwrap_or("").to_string()
    }
    fn list(v: &Value) -> Vec<String> {
        v.as_array().into_iter().flatten().map(text).collect()
    }
    fn map<T>(v: &Value, f: fn(&Value) -> T) -> BTreeMap<String, T> {
        let all = v.as_object().into_iter().flatten();
        all.map(|(k, v)| (k.clone(), f(v))).collect()
    }
    fn now(v: &Value) -> u64 {
        v["now"].as_u64().unwrap_or(0)
    }
    fn task(v: &Value) -> Task {
        Task {
            name: text(&v["name"]),
            value: text(&v["value"]),
            args: list(&v["args"]),
            now: now(v),
        }
    }
    fn req(v: &Value) -> Request {
        Request {
            method: text(&v["method"]),
            scheme: text(&v["scheme"]),
            host: text(&v["host"]),
            path: text(&v["path"]),
            query: text(&v["query"]),
            client: text(&v["client"]),
            headers: map(&v["headers"], text),
            args: list(&v["args"]),
            options: map(&v["options"], list),
            now: now(v),
            random: text(&v["random"]),
        }
    }

    pub fn present<T: Dns>(v: Value) -> Result<Value, String> {
        T::present(&task(&v))
    }
    pub fn cleanup<T: Dns>(v: Value) -> Result<Value, String> {
        T::cleanup(&task(&v), v["state"].clone()).map(|_| Value::Null)
    }
    pub fn address<T: Address>(v: Value) -> Result<Value, String> {
        let p = Point {
            name: text(&v["name"]),
            ip: text(&v["ip"]),
            kind: text(&v["type"]),
            args: list(&v["args"]),
            now: now(&v),
        };
        T::address(&p).map(|_| Value::Null)
    }
    pub fn addresses<T: Addresses>(_: Value) -> Result<Value, String> {
        T::addresses().map(|a| json!(a))
    }
    pub fn check<T: Http>(v: Value) -> Result<Value, String> {
        T::check(&req(&v)).map(|_| Value::Null)
    }
    pub fn request<T: Http>(v: Value) -> Result<Value, String> {
        T::request(&req(&v)).map(Verdict::json)
    }
    pub fn after<T: After>(v: Value) -> Result<Value, String> {
        let visit = Visit {
            request: req(&v),
            status: v["status"].as_u64().unwrap_or(0) as u16,
            headers: map(&v["response"], text),
        };
        T::after(&visit).map(|_| Value::Null)
    }
}

/// Stand in for the provider in tests.
#[cfg(not(target_arch = "wasm32"))]
pub mod test {
    use super::*;
    use std::cell::RefCell;

    type Server = Box<dyn FnMut(&Value) -> (u16, String)>;
    thread_local! {
        static SERVER: RefCell<Option<Server>> = const { RefCell::new(None) };
    }

    /// Answer every request of this test with `f`. It gets `method`, `url`, `headers`, `body`.
    pub fn serve(f: impl FnMut(&Value) -> (u16, String) + 'static) {
        SERVER.with(|s| *s.borrow_mut() = Some(Box::new(f)));
    }

    pub(crate) fn ask(req: &Value) -> Value {
        SERVER.with(|s| match s.borrow_mut().as_mut() {
            Some(f) => {
                let (status, body) = f(req);
                json!({"status": status, "body": body})
            }
            None => json!({"err": "no server, see nginr_plugin::test::serve"}),
        })
    }

    pub fn point(name: &str, ip: &str, args: &[&str]) -> Point {
        Point {
            name: name.into(),
            ip: ip.into(),
            kind: if ip.contains(':') { "AAAA" } else { "A" }.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
            now: 1_440_938_160,
        }
    }

    pub fn task(name: &str, value: &str, args: &[&str]) -> Task {
        Task {
            name: name.into(),
            value: value.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
            now: 1_440_938_160,
        }
    }
}

/// Make a plugin of a type, see the top of this page.
#[macro_export]
macro_rules! plugin {
    ($t:ident {
        name: $name:literal,
        about: $about:literal,
        does: [$($does:ident),+ $(,)?],
        hosts: [$($host:literal),+ $(,)?]
        $(, args: [$($arg:literal),+ $(,)?])?
        $(, options: [$($option:literal),+ $(,)?])?
        $(, paths: [$($path:literal),+ $(,)?])?
        $(, wait: $wait:literal)?
        $(,)?
    }) => {
        #[cfg(target_arch = "wasm32")]
        const _: () = {
            const ABOUT: &str = concat!(
                "{\"api\":1,\"name\":\"", $name, "\",\"version\":\"", env!("CARGO_PKG_VERSION"),
                "\",\"about\":\"", $about, "\"",
                $(",\"args\":", $crate::list!($($arg),+),)?
                $(",\"options\":", $crate::list!($($option),+),)?
                $(",\"paths\":", $crate::list!($($path),+),)?
                $(",\"wait\":", $wait,)?
                ",\"hosts\":", $crate::list!($($host),+), "}"
            );
            #[used]
            #[unsafe(link_section = "nginr")]
            static SECTION: [u8; ABOUT.len()] = {
                let (mut out, from, mut i) = ([0; ABOUT.len()], ABOUT.as_bytes(), 0);
                while i < out.len() {
                    out[i] = from[i];
                    i += 1;
                }
                out
            };
            $($crate::export!($does $t);)+
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! list {
    ($first:literal $(, $more:literal)*) => {
        concat!("[\"", $first, "\"" $(, ",\"", $more, "\"")*, "]")
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! export {
    (dns $t:ident) => {
        $crate::export!(@ present $t);
        $crate::export!(@ cleanup $t);
    };
    (address $t:ident) => { $crate::export!(@ address $t); };
    (addresses $t:ident) => { $crate::export!(@ addresses $t); };
    (after $t:ident) => { $crate::export!(@ after $t); };
    (http $t:ident) => {
        $crate::export!(@ check $t);
        $crate::export!(@ request $t);
    };
    (@ $f:ident $t:ident) => {
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $f(ptr: usize, len: usize) -> u64 {
            unsafe { $crate::wasm::call(ptr, len, $crate::glue::$f::<$t>) }
        }
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn zones() {
        let t = super::test::task("_acme-challenge.a.example.co.uk", "", &[]);
        assert_eq!(
            t.zones(),
            [
                ("a.example.co.uk", "_acme-challenge"),
                ("example.co.uk", "_acme-challenge.a"),
                ("co.uk", "_acme-challenge.a.example"),
            ]
        );
    }
}
