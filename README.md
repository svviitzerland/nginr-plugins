# nginr plugins

Plugins for [nginr](https://github.com/svviitzerland/nginr). Experimental, things may still change.

```sh
sudo nginr add oidc       # install or update
nginr plugins             # see all of them
sudo nginr remove oidc
```

## Plugins

| Name | What it does |
|---|---|
| [`cloudflare-ips`](plugins/cloudflare-ips) | Addresses of Cloudflare, kept up to date |
| [`duckdns`](plugins/duckdns) | DNS at DuckDNS |
| [`hetzner`](plugins/hetzner) | DNS at Hetzner |
| [`netcup`](plugins/netcup) | DNS at netcup |
| [`oidc`](plugins/oidc) | Login with Google, Keycloak, Authentik and others |
| [`route53`](plugins/route53) | DNS at Amazon Route 53 |
| [`spamhaus-drop`](plugins/spamhaus-drop) | Networks run by criminals, to block them |

`nginr add` shows what to write in your config. The [guide](https://github.com/svviitzerland/nginr/blob/main/docs/plugins.md) has examples.

Plugins that need an account are not tested with a real one (yet). If you use one, [tell us](https://github.com/svviitzerland/nginr-plugins/issues) how it went.

## Safety

Plugins run in a sandbox. They have no access to your files and can only reach the hosts that `nginr add` shows you. Every plugin in the list is reviewed, and nginr checks that you get exactly that file.

A plugin does see what you give it, such as an API token. Use a token that can do as little as possible.

## Write your own

Start from a plugin that is close to yours and use the [SDK](sdk/src/lib.rs).

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p duckdns
nginr add target/wasm32-unknown-unknown/release/duckdns.wasm
```

Then open a pull request. Your plugin can live here in `plugins/`, or in your own repository with an entry in [index.json](index.json), which `python3 index.py <folder>` prints for you.

Other languages work too, see [the interface](https://github.com/svviitzerland/nginr/blob/main/docs/plugins.md#write-one).
