# route53

DNS at Amazon Route 53.

```sh
sudo nginr add route53
```

## Setup

Create an IAM user with an access key and this policy. Put the id of your hosted zone in place of `ZONEID`.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": "route53:ListHostedZonesByName",
      "Resource": "*"
    },
    {
      "Effect": "Allow",
      "Action": ["route53:ListResourceRecordSets", "route53:ChangeResourceRecordSets"],
      "Resource": "arn:aws:route53:::hostedzone/ZONEID"
    }
  ]
}
```

Only public zones are used.

## Wildcard certificate

```nginr
*.example.com {
	tls {
		dns route53 {$AWS_ACCESS_KEY_ID} {$AWS_SECRET_ACCESS_KEY}
	}
	reverse_proxy localhost:3000
}
```

## Dynamic DNS

For a server at home whose address changes. nginr looks every five minutes and points the name at the new address.

```nginr
{
	dynamic_dns route53 {$AWS_ACCESS_KEY_ID} {$AWS_SECRET_ACCESS_KEY} {
		domains home.example.com
	}
}
```

Add a line `ipv6` in the braces to set the IPv6 address too.

`{$NAME}` reads an environment variable, so that secrets stay out of the config. Run `nginr reload` after a change.
