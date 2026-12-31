# plausible

Counts visitors with [Plausible](https://plausible.io), in their cloud or on your own server. No script in your pages and no change to your app.

It needs a nginr newer than 0.7.3.

```sh
sudo nginr add plausible
```

```nginr
example.com {
	plugin plausible https://plausible.io example.com
	reverse_proxy localhost:3000
}
```

## Setup

1. Add your site in Plausible
2. Put the address of Plausible and the name of the site there into the config, as above
3. Run `nginr reload` and open a page

For your own Plausible write its address, such as `https://plausible.example.com`. It has to be `https://`.

## Good to know

* Only pages that people open are counted. Pictures, errors and pages a browser loads ahead are not
* The address and the browser of a visitor go to Plausible, which needs them to count visitors
* Of the query only `utm_…`, `ref` and `source` are sent, so no tokens or searches
* Visitors do not wait for it. If Plausible is down, the site goes on and those visits are missing
* Behind a proxy or CDN set `trusted_proxies`, or every visitor has the address of the proxy
* Do not use the script of Plausible as well, or each visit counts twice
* An app that changes pages without loading them, such as a single page app, only counts the first one
