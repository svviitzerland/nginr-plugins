# hetzner

DNS at Hetzner.

```sh
sudo nginr add hetzner
```

## Setup

Your domain has to be in the DNS section of the [Hetzner Console](https://console.hetzner.com). Create an API token in the same project, with permission to read and write.

## Wildcard certificate

```nginr
*.example.com {
	tls {
		dns hetzner {$HETZNER_TOKEN}
	}
	reverse_proxy localhost:3000
}
```

## Dynamic DNS

For a server at home whose address changes. nginr looks every five minutes and points the name at the new address.

```nginr
{
	dynamic_dns hetzner {$HETZNER_TOKEN} {
		domains home.example.com
	}
}
```

Add a line `ipv6` in the braces to set the IPv6 address too.

`{$NAME}` reads an environment variable, so that secrets stay out of the config. Run `nginr reload` after a change.

The old dns.hetzner.com and its tokens do not work.
