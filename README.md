# nginr plugins (experimental)

Plugins for [nginr](https://github.com/svviitzerland/nginr), for now DNS providers for wildcard certificates.

> Plugins are new and need a version of nginr that has `nginr add`. The interface may still change. The three below are tested against stand-ins for the providers and not yet with real accounts. If you use one, [tell us](https://github.com/svviitzerland/nginr-plugins/issues) how it went.

```sh
sudo nginr add hetzner
```

```nginr
*.example.com {
	tls {
		dns hetzner {$HETZNER_TOKEN}
	}
	reverse_proxy localhost:3000
}
```

| Plugin | Write in `tls` |
|---|---|
| `hetzner` | `dns hetzner <api token>` |
| `netcup` | `dns netcup <customer number> <api key> <api password>` |
| `route53` | `dns route53 <access key id> <secret access key>` |

Cloudflare is built into nginr and needs no plugin.

## Is it safe

A plugin is a WebAssembly file that nginr runs in a sandbox. It has no files, no environment and no network. It can only ask nginr for HTTPS requests to the hosts it names, and `nginr add` shows you which ones those are. nginr installs a file from here only if its SHA-256 is the one in [index.json](index.json).

A plugin does get the API token you give it, and it can change the DNS records that token can change. Use a token for one zone where your provider has them.

## Write one

Copy [plugins/hetzner](plugins/hetzner/src/lib.rs), the shortest one. You write two functions, `present` adds a TXT record and `cleanup` removes it. The [sdk](sdk/src/lib.rs) does the rest.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p hetzner
nginr add target/wasm32-unknown-unknown/release/hetzner.wasm
```

Tests need no account. `nginr_plugin::test::serve` stands in for the provider.

Then open a pull request, in one of two ways.

* Add your plugin to `plugins/`. It is built and released here
* Keep it in a repository of your own and add its entry to `index.json`. `python3 index.py <folder>` prints one, change the `url` to where your file is

Before a plugin gets in, someone reads its code and checks that it leaves other records alone, talks only to its provider and says clearly what went wrong.

Other languages work too, see [the interface](https://github.com/svviitzerland/nginr/blob/main/docs/plugins.md).
