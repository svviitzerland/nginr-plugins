# oidc

Login with Google, Microsoft Entra, Keycloak, Authentik and other OpenID Connect providers.

```sh
sudo nginr add oidc
```

```nginr
app.example.com {
	plugin oidc https://accounts.google.com {$OIDC_ID} {$OIDC_SECRET} {
		allow me@gmail.com *@example.com
	}
	reverse_proxy localhost:3000
}
```

## Setup

1. Create an OAuth client for a web application at your provider. For Google that is in the [Cloud console](https://console.cloud.google.com/apis/credentials)
2. Set the redirect address to `https://app.example.com/.auth/callback`
3. Put the client id and secret into the config as above and run `nginr reload`

| Provider | Issuer |
|---|---|
| Google | `https://accounts.google.com` |
| Microsoft Entra | `https://login.microsoftonline.com/<tenant id>/v2.0` |
| Keycloak | `https://<host>/realms/<realm>` |
| Authentik | `https://<host>/application/o/<app>/` |

## Options

| Option | Meaning |
|---|---|
| `allow` | Who gets in. An address, `*@example.com`, or `*` for everyone with an account there. For Google that is the whole world |
| `hours` | How long a login lasts, 24 if not set |

## Good to know

* Your app gets the address of the user in the header `X-Auth-Email`
* `/.auth/logout` logs out in that browser
* Someone you take off `allow` is out after a reload
* `plugin /admin/* oidc ...` protects only a part of a site. In the other parts a client can send `X-Auth-Email` itself, so do not trust it there
* Put the plugin into the site and not into a `handle` for some paths, or the way back from the login is missing
