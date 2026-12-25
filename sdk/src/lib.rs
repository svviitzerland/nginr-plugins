//! Write a DNS plugin for nginr. Experimental, the interface may still change.
//!
//! ```ignore
//! use nginr_plugin::{Dns, Task, Value, fetch, json};
//!
//! pub struct Example;
//! nginr_plugin::dns!(Example {
//!     name: "example",
//!     about: "DNS records at Example",
//!     hosts: ["api.example.com"],
//!     args: ["api token"],
//!     wait: 30,
//! });
//!
//! impl Dns for Example {
//!     fn present(t: &Task) -> Result<Value, String> {
//!         let r = fetch("POST", "https://api.example.com/txt", &[], &t.value)?;
//!         r.ok()?;
//!         Ok(json!("whatever cleanup needs"))
//!     }
//!     fn cleanup(t: &Task, state: Value) -> Result<(), String> {
//!         Ok(())
//!     }
//! }
//! ```
//!
//! A plugin can only reach its `hosts`, over HTTPS. Everything else is closed to it.

pub use serde_json::{self, Value, json};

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

pub trait Dns {
    /// Add the record and leave others with the same name alone: a certificate for a name
    /// and one for its wildcard use the same one. What it returns is given to `cleanup`.
    fn present(task: &Task) -> Result<Value, String>;
    fn cleanup(task: &Task, state: Value) -> Result<(), String>;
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

    /// # Safety
    /// As for [`take`].
    pub unsafe fn call(
        ptr: usize,
        len: usize,
        f: fn(&Task, Value) -> Result<Value, String>,
    ) -> u64 {
        let input = unsafe { take((ptr as u64) << 32 | len as u64) };
        let mut v: Value = serde_json::from_slice(&input).unwrap_or_default();
        let state = v["state"].take();
        let out = match f(&task(&v), state) {
            Ok(v) => json!({"ok": v}),
            Err(e) => json!({"err": e}),
        };
        let out = Box::leak(out.to_string().into_bytes().into_boxed_slice());
        (out.as_ptr() as u64) << 32 | out.len() as u64
    }

    fn task(v: &Value) -> Task {
        let text = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let args = v["args"].as_array().into_iter().flatten();
        Task {
            name: text("name"),
            value: text("value"),
            args: args.map(|a| a.as_str().unwrap_or("").to_string()).collect(),
            now: v["now"].as_u64().unwrap_or(0),
        }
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

    pub fn task(name: &str, value: &str, args: &[&str]) -> Task {
        Task {
            name: name.into(),
            value: value.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
            now: 1_440_938_160,
        }
    }
}

/// Make a plugin of a type that is [`Dns`].
#[macro_export]
macro_rules! dns {
    ($t:ty {
        name: $name:literal,
        about: $about:literal,
        hosts: [$host0:literal $(, $host:literal)* $(,)?],
        args: [$arg0:literal $(, $arg:literal)* $(,)?],
        wait: $wait:literal $(,)?
    }) => {
        #[cfg(target_arch = "wasm32")]
        const _: () = {
            const ABOUT: &str = concat!(
                "{\"api\":1,\"name\":\"", $name, "\",\"version\":\"", env!("CARGO_PKG_VERSION"),
                "\",\"about\":\"", $about, "\",\"hosts\":[\"", $host0, "\"", $(",\"", $host, "\"",)*
                "],\"args\":[\"", $arg0, "\"", $(",\"", $arg, "\"",)* "],\"wait\":", $wait, "}"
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

            #[unsafe(no_mangle)]
            unsafe extern "C" fn present(ptr: usize, len: usize) -> u64 {
                unsafe { $crate::wasm::call(ptr, len, |t, _| <$t as $crate::Dns>::present(t)) }
            }
            #[unsafe(no_mangle)]
            unsafe extern "C" fn cleanup(ptr: usize, len: usize) -> u64 {
                unsafe {
                    $crate::wasm::call(ptr, len, |t, state| {
                        <$t as $crate::Dns>::cleanup(t, state).map(|_| $crate::Value::Null)
                    })
                }
            }
        };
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
