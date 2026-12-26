<script>
  import Copy from "./Copy.svelte";
  import Modal from "./Modal.svelte";
  import { ask, named, words } from "./lib.svelte.js";
  let { old, ways, tunnels, saved, close } = $props();
  // svelte-ignore state_referenced_locally: a new form is made for each site
  const o = old ?? { address: "", kind: "proxy", to: [], allow: [], rate: "", login: null, firewall: false, off: false };
  let kind = $state(o.kind);
  let address = $state(o.address);
  let to = $state(o.to.join(", "));
  // a site that shares without saying how keeps that until somebody chooses
  const random = o.to.length > 1 && !o.balance;
  let balance = $state(random ? null : (o.balance ?? "smart"));
  let several = $derived(kind === "proxy" && ways.length > 0 && words(to).length > 1);
  // these are made on the server, and where they lead is only changed there
  const fixed = o.kind === "files" || o.kind === "stream" || o.kind === "ui";
  // what goes into a tunnel: a website, or a port for anything else
  let way = $state("web");
  let tunnel = $state(tunnels?.[0]?.name ?? "");
  let opens = $state("");
  let port = $derived(o.kind === "stream" || (kind === "tunnel" && way !== "web"));
  let port_of_app = $state("3000");
  let made = $state.raw(null);
  let firewall = $state(o.firewall);
  let login = $state(!!o.login);
  let user = $state(o.login?.user ?? "");
  let password = $state("");
  let allow = $state(o.allow.join(", "));
  let rate = $state(o.rate ?? "");
  let on = $state(!o.off);
  // an older nginr does not say which tunnels there are
  const kinds = { proxy: "An app", ...(tunnels && { tunnel: "Behind a router" }), redirect: "A redirect", ai: "AI models" };
  const shares = { smart: "Smart", round_robin: "In turns", sticky: "Same visitor, same copy" };

  /** `app` of app.example.com, or app-2 if there is one already. */
  function name_of(address) {
    const first = address.trim().toLowerCase().replace(/^https?:\/\//, "").split(/[.:/]/)[0].replace(/[^a-z0-9-]/g, "").slice(0, 30);
    const name = first || "home";
    const taken = (n) => tunnels.some((t) => t.name === n);
    let n = name;
    for (let i = 2; taken(n); i++) n = `${name}-${i}`;
    return n;
  }
  function command(r) {
    const { name, key } = r.tunnels[0];
    const at = new URL(r.url);
    // the other side connects to the HTTPS port
    const server = at.protocol === "https:" && !r.url.includes("*") ? at.host : "<a name of this server>";
    const as = name === server.split(".")[0] ? "" : ` --name ${name}`;
    return { key: `export NGINR_TUNNEL_KEY=${key}`, run: `nginr tunnel ${server}${as} --to localhost:${port_of_app}` };
  }
  async function run() {
    if (kind === "tunnel" && way !== "web") {
      if (!tunnel) throw new Error("Add a website behind the router first, then its ports.");
      await ask("POST", "/sites", { address: `${way}/:${opens}`, kind: "stream", to: [`tunnel/${tunnel}/${opens}`], allow: words(allow) });
      made = { more: `${way === "udp" ? "--udp" : "--to"} ${opens}=localhost:${port_of_app}` };
      saved();
      return false;
    }
    const router = kind === "tunnel";
    const r = await ask("POST", "/sites", {
      address, kind: router ? "proxy" : kind, firewall, rate: rate.trim(), off: !on,
      to: fixed ? o.to : router ? [`tunnel/${name_of(address)}`] : kind === "ai" ? [] : kind === "redirect" ? [to.trim()] : words(to),
      ...(router && { shows_key: true }),
      // an older nginr does not know the word
      ...(several && { balance }),
      ...(fixed && o.balance && { balance: o.balance }),
      allow: words(allow),
      login: login ? { user: user.trim(), password } : null,
      ...(old && { was: old.address }),
    });
    if (router) {
      // the key is shown only now, so nothing may come before it
      made = command(r);
      saved();
      return false;
    }
    await saved();
  }
  async function remove() {
    await ask("DELETE", named("/sites", old.address));
    await saved();
  }
</script>

{#if made}
<Modal title="Now connect your app" save="I have copied it" {close}>
  {#if made.more}
  <p class="muted">Add this to the <code>nginr tunnel</code> command on the machine with your app, and start it again.</p>
  <Copy text={made.more} />
  <p class="muted">The port is open now. If this server has a firewall, open it there too.</p>
  {:else}
  <p class="muted">Run this on the machine with your app, where nginr is installed too. The key is shown only this once.</p>
  <Copy text={made.key} />
  <Copy text={made.run} />
  <p class="muted">The site is online as soon as it says connected.</p>
  {/if}
</Modal>
{:else}
<Modal title={old ? old.address : "Add a site"} save={old ? "Save" : "Add site"} {run} remove={old && remove} {close}>
  {#if old}
    <label class="check"><input type="checkbox" bind:checked={on} /><span><b>On</b><span>Off keeps everything here, but nobody gets an answer.</span></span></label>
  {:else}
    <fieldset class="field"><legend>What is it</legend>
      <div class="pick">{#each Object.entries(kinds) as [k, t] (k)}<button type="button" aria-pressed={kind === k} onclick={() => (kind = k)}>{t}</button>{/each}</div>
    </fieldset>
  {/if}
  {#if kind === "tunnel"}
    <fieldset class="field"><legend>What goes through</legend>
      <div class="pick">{#each [["web", "A website"], ["tcp", "TCP"], ["udp", "UDP"]] as [k, t] (k)}<button type="button" aria-pressed={way === k} onclick={() => (way = k)}>{t}</button>{/each}</div>
      {#if way === "tcp"}<small>For SSH, databases and some games.</small>{:else if way === "udp"}<small>For WireGuard, DNS and most games.</small>{/if}
    </fieldset>
  {/if}
  {#if !port}<label class="field"><span>Address</span><input required placeholder="app.example.com" autocapitalize="off" spellcheck="false" bind:value={address} /><small>The name has to point at this server. The certificate comes by itself.</small></label>{/if}
  {#if kind === "proxy"}
    <label class="field"><span>Where the app runs</span><input required placeholder="localhost:3000" autocapitalize="off" spellcheck="false" bind:value={to} /><small>For several, put a comma between them.</small></label>
    {#if several}
      <fieldset class="field"><legend>How to share the requests</legend>
        <div class="pick">
          {#each ways.filter((w) => shares[w]) as w (w)}<button type="button" aria-pressed={balance === w} onclick={() => (balance = w)}>{shares[w]}</button>{/each}
          {#if random}<button type="button" aria-pressed={balance === null} onclick={() => (balance = null)}>At random</button>{/if}
        </div>
        {#if balance === "smart"}<small>Each goes to the copy that answers soonest.</small>{/if}
      </fieldset>
    {/if}
  {:else if kind === "tunnel" && port}
    {#if tunnels.length}
      <fieldset class="field"><legend>Through which tunnel</legend>
        <div class="pick">{#each tunnels as t (t.name)}<button type="button" aria-pressed={tunnel === t.name} onclick={() => (tunnel = t.name)}>{t.name}</button>{/each}</div>
      </fieldset>
      <div class="two">
        <label class="field"><span>Port on this server</span><input required inputmode="numeric" pattern="[0-9]+" placeholder="2222" bind:value={opens} /></label>
        <label class="field"><span>Port of the app</span><input required inputmode="numeric" pattern="[0-9]+" bind:value={port_of_app} /><small>On its own machine</small></label>
      </div>
    {:else}
      <p class="muted">There is no tunnel yet. Add a website behind the router first, then its ports.</p>
    {/if}
  {:else if kind === "tunnel"}
    <label class="field"><span>Port of the app on its machine</span><input required inputmode="numeric" pattern="[0-9]+" bind:value={port_of_app} /><small>The app connects to this server, so no port has to be open there. After this you get the command to run.</small></label>
  {:else if fixed && o.to.length}
    <div class="field"><span>{kind === "files" ? "Folder" : "Leads to"}</span><p class="to">{o.to.join(", ")}</p><small>This is changed on the server, with <code>nginr site add</code>.</small></div>
  {:else if kind === "redirect"}
    <label class="field"><span>Send visitors to</span><input required placeholder="https://example.com" autocapitalize="off" spellcheck="false" bind:value={to} /></label>
  {/if}
  {#if port}
    <label class="field"><span>Only these networks</span><input placeholder="Everybody" autocapitalize="off" spellcheck="false" bind:value={allow} /><small>Such as 10.0.0.0/8. Without it the port is open to all.</small></label>
  {:else}
  <details open={!!(o.login || o.firewall || o.allow.length || o.rate)}>
    <summary>Protection</summary>
    <div class="more">
      <label class="check"><input type="checkbox" bind:checked={login} /><span><b>Ask for a login</b><span>The browser asks before anything is shown.</span></span></label>
      {#if login}
        <div class="two">
          <label class="field"><span>Name</span><input required autocomplete="off" autocapitalize="off" bind:value={user} /></label>
          <label class="field"><span>Password</span><input type="password" autocomplete="new-password" required={!o.login} placeholder={o.login ? "As it was" : ""} bind:value={password} /></label>
        </div>
      {/if}
      <label class="check"><input type="checkbox" bind:checked={firewall} /><span><b>Firewall</b><span>Stops requests that look like an attack. It can stop a good one too, so try your app after.</span></span></label>
      <div class="two">
        <label class="field"><span>Only these networks</span><input placeholder="Everybody" autocapitalize="off" spellcheck="false" bind:value={allow} /><small>Such as 10.0.0.0/8</small></label>
        <label class="field"><span>Limit for each visitor</span><input placeholder="No limit" autocapitalize="off" spellcheck="false" bind:value={rate} /><small>Such as 20r/s</small></label>
      </div>
    </div>
  </details>
  {/if}
</Modal>
{/if}

<style>
  .to { overflow-wrap: anywhere; }
</style>
