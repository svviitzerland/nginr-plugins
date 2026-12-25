# cloudflare-ips

The addresses of Cloudflare, fetched twice a day.

```sh
sudo nginr add cloudflare-ips
```

Behind Cloudflare every visitor seems to come from Cloudflare. With this nginr knows who the visitor really is, for logs, rate limits, bans and access rules.

```nginr
{
	trusted_proxies cloudflare-ips
}

example.com {
	reverse_proxy localhost:3000
}
```

Run `nginr reload` after a change. If Cloudflare can not be reached, the last list stays in use.
