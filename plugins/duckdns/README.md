# duckdns

DNS at [DuckDNS](https://www.duckdns.org), free names for a server at home.

```sh
sudo nginr add duckdns
```

## Setup

Log in at [duckdns.org](https://www.duckdns.org) and add a name. The token is at the top of that page.

## Wildcard certificate

```nginr
*.me.duckdns.org {
	tls {
		dns duckdns {$DUCKDNS_TOKEN}
	}
	reverse_proxy localhost:3000
}
```

## Dynamic DNS

For a server at home whose address changes. nginr looks every five minutes and points the name at the new address.

```nginr
{
	dynamic_dns duckdns {$DUCKDNS_TOKEN} {
		domains me.duckdns.org
	}
}
```

Add a line `ipv6` in the braces to set the IPv6 address too.

`{$NAME}` reads an environment variable, so that secrets stay out of the config. Run `nginr reload` after a change.
