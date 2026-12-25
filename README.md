# nginr plugins (experimental)

Plugins for [nginr](https://github.com/svviitzerland/nginr).

> Plugins are new and need a version of nginr that has `nginr add`. The interface may still change. Those that need an account are tested against stand-ins for the providers and not yet with real accounts. If you use one, [tell us](https://github.com/svviitzerland/nginr-plugins/issues) how it went.

```sh
sudo nginr add oidc
```

```nginr
app.example.com {
	plugin oidc https://accounts.google.com {$ID} {$SECRET} {
		allow *@example.com
	}
	reverse_proxy localhost:3000
}
```

| Plugin | For | Write |
|---|---|---|
| `oidc` | Login with Google, Microsoft Entra, Keycloak, Authentik and others | `plugin oidc <issuer> <client id> <client secret> { allow <who> }` |
| `cloudflare-ips` | The real address of visitors behind Cloudflare | `trusted_proxies cloudflare-ips` |
| `spamhaus-drop` | Keep out networks run by criminals | `deny spamhaus-drop` |
| `duckdns` | Names under duckdns.org | `dns duckdns <token>` |
| `hetzner` | DNS at Hetzner | `dns hetzner <api token>` |
| `netcup` | DNS at netcup | `dns netcup <customer number> <api key> <api password>` |
| `route53` | DNS at Amazon | `dns route53 <access key id> <secret access key>` |

`dns` goes into `tls` and gets you wildcard certificates. The same words after `dynamic_dns` in the global options point a name at a server whose address changes. Cloudflare is built into nginr for both. [More on how to use them](https://github.com/svviitzerland/nginr/blob/main/docs/plugins.md).

## Is it safe

A plugin is a WebAssembly file that nginr runs in a sandbox. It has no files, no environment and no network. It can only ask nginr for HTTPS requests to the hosts it names, and `nginr add` shows you which ones those are. nginr installs a file from here only if its SHA-256 is the one in [index.json](index.json).

A plugin does get the API token you give it and can do what that token can do. Use a token for one zone where your provider has them. `oidc` also sees the headers of the requests it looks at.

## Write one

Copy the one that is closest to yours. [cloudflare-ips](plugins/cloudflare-ips/src/lib.rs) for a list of addresses, [duckdns](plugins/duckdns/src/lib.rs) for a DNS provider or [oidc](plugins/oidc/src/lib.rs) for something that looks at requests. You write one or two functions and the [sdk](sdk/src/lib.rs) does the rest.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p duckdns
nginr add target/wasm32-unknown-unknown/release/duckdns.wasm
```

Tests need no account. `nginr_plugin::test::serve` stands in for the provider.

Then open a pull request, in one of two ways.

* Add your plugin to `plugins/`. It is built and released here
* Keep it in a repository of your own and add its entry to `index.json`. `python3 index.py <folder>` prints one, change the `url` to where your file is

Before a plugin gets in, someone reads its code and checks that it does only what it says, leaves other records alone and says clearly what went wrong.

Other languages work too, see [the interface](https://github.com/svviitzerland/nginr/blob/main/docs/plugins.md).
