# The interface between nginr and a plugin

With Rust, use the [SDK](sdk/src/lib.rs) and you need none of this. It is for other languages. Experimental, it may still change.

A plugin is a WebAssembly module with a custom section named `nginr` that describes it.

```json
{
  "api": 1,
  "name": "hetzner",
  "version": "0.2.0",
  "about": "DNS records at Hetzner",
  "hosts": ["api.hetzner.cloud"],
  "args": ["api token"],
  "wait": 30
}
```

| Field | Meaning |
|---|---|
| `hosts` | All it can reach. `{issuer}` is the host in the argument named `issuer`, which works with any name |
| `args` | What a user writes after the name |
| `options` | What a user may write in the braces of `plugin` |
| `paths` | Paths of its own, such as `/.auth/*`. It gets them even if a matcher sends it only others |
| `wait` | How many seconds a new record takes to reach every name server |

It exports its `memory`, `alloc(len: i32) -> i32` which returns room for `len` bytes, and at least one of these. If it has `free(ptr: i32, len: i32)`, nginr gives each answer back through it.

| Function | Gets | Returns in `ok` |
|---|---|---|
| `present` | `name`, `value`, `args`, `now` | Anything. Adds a TXT record |
| `cleanup` | the same and `state`, what `present` returned | Nothing. Removes it |
| `address` | `name`, `type` (`A` or `AAAA`), `ip`, `args`, `now` | Nothing. Points the name there |
| `addresses` | `now` | A list of networks |
| `request` | `method`, `scheme`, `host`, `path`, `query`, `client`, `headers`, `args`, `options`, `now`, `random` | `{"set": {…}, "remove": […]}` to change headers and go on, or `{"status", "headers", "body"}` as the answer |
| `after` | the same as `request`, and `status` and `response`, the headers of the answer | Nothing. Runs in the background once the answer is on its way. If too many wait, some are left out |
| `check` | `args`, `options` | Nothing. Looks at the config when it is loaded, for a plugin with `request` or `after` |

All of them have the form `(ptr: i32, len: i32) -> i64`, get JSON and return JSON. An `i64` is the address in the upper 32 bits and the length in the lower ones. The answer is `{"ok": …}` or `{"err": "what went wrong"}`.

A plugin with `request` or `after` stays in memory between requests, in more than one copy. The others start fresh each time.

The one import is `nginr.fetch(ptr: i32, len: i32) -> i64`. It takes `{"method", "url", "headers", "body"}` and answers `{"status", "body"}` or `{"err"}`, in memory from `alloc`. Redirects are not followed.

To try it, run `nginr add ./my.wasm`. The option `api http://localhost:8080` in the braces sends its requests to a server of yours instead. With a build of nginr from source, one test does a whole round with a DNS plugin.

```sh
PLUGIN=my.wasm ARGS=token NAME=_acme-challenge.example.com cargo test --test plugins a_real -- --ignored
```
