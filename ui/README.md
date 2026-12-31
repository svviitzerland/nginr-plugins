# ui

The web interface of nginr. Sites, AI providers, keys, bans and users in the browser, with a light and a dark look.

It needs nginr 0.5.0 or newer, 0.7.3 for tunnels, and the one after that for codes of an authenticator app.

```sh
sudo nginr add ui
```

```
admin.example.com {
	ui
}
```

```sh
sudo systemctl reload nginr
nginr ui password
```

[All about it](https://github.com/svviitzerland/nginr/blob/main/docs/ui.md)

## What is in it

Only what a browser runs. `ui.wasm` has no code for the server, nginr hands out the files in it and answers what they ask. It is made with Svelte and loads nothing from other servers.

## Change it

```sh
npm ci --ignore-scripts
npm run build
nginr add dist/ui.wasm
```

`npm run dev` shows changes at once. It takes the data from a nginr with `ui` on `http://localhost:8080`.
