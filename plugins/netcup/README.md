# netcup

DNS at netcup.

```sh
sudo nginr add netcup
```

## Setup

You need your customer number, an API key and an API password. Create the last two in the [customer control panel](https://www.customercontrolpanel.de). The domain has to use the name servers of netcup.

## Wildcard certificate

```nginr
*.example.com {
	tls {
		dns netcup {$NETCUP_CUSTOMER} {$NETCUP_KEY} {$NETCUP_PASSWORD}
	}
	reverse_proxy localhost:3000
}
```

## Dynamic DNS

For a server at home whose address changes. nginr looks every five minutes and points the name at the new address.

```nginr
{
	dynamic_dns netcup {$NETCUP_CUSTOMER} {$NETCUP_KEY} {$NETCUP_PASSWORD} {
		domains home.example.com
	}
}
```

Add a line `ipv6` in the braces to set the IPv6 address too.

`{$NAME}` reads an environment variable, so that secrets stay out of the config. Run `nginr reload` after a change.
