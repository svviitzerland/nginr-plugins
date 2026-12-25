# spamhaus-drop

Blocks networks that are run by criminals, from the [DROP list](https://www.spamhaus.org/blocklists/do-not-route-or-peer/) of The Spamhaus Project. Fetched twice a day.

```sh
sudo nginr add spamhaus-drop
```

```nginr
example.com {
	deny spamhaus-drop
	reverse_proxy localhost:3000
}
```

Clients from these networks get a `403`. Run `nginr reload` after a change. If Spamhaus can not be reached, the last list stays in use.

Behind a proxy or CDN, set `trusted_proxies` too, or nginr only sees the address of the proxy.
