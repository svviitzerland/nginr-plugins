<script>
  import { untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import SiteForm from "./SiteForm.svelte";
  import { app, ask } from "./lib.svelte.js";
  let all = $state.raw(null);
  let open = $state.raw(null);
  let error = $state("");
  const load = async () => {
    try {
      all = await ask("GET", "/sites");
      error = "";
    } catch (e) {
      error = e.message;
    }
  };
  $effect(() => {
    app.back;
    untrack(load);
  });
  // a machine can connect or leave at any time
  $effect(() => {
    const t = setInterval(() => !document.hidden && app.in && !app.lost && all?.tunnels?.length && load(), 5000);
    return () => clearInterval(t);
  });
  const saved = async () => {
    await load();
    // a new certificate takes a few seconds
    setTimeout(load, 6000);
  };
  const from = { config: "Nginrfile", docker: "Container", kubernetes: "Kubernetes", nomad: "Nomad" };
  const goes = (s) => ({ ai: "Your AI providers", ui: "This web interface", redirect: `Sends visitors to ${s.to[0]}`, files: `Folder ${s.to[0]}` })[s.kind] ?? s.to.map(at).join(", ");
  // `tunnel/home/blog` is the app blog behind the tunnel home
  const at = (u) => (u.startsWith("tunnel/") ? `Tunnel ${u.slice(7).replace("/", ", ")}` : u);
  const gone = (s) => (all.tunnels ?? []).some((t) => !t.up && s.to.some((u) => u === `tunnel/${t.name}` || u.startsWith(`tunnel/${t.name}/`)));
</script>

<div class="head">
  <div><h1>Sites</h1><p>Each address gets its certificate by itself.</p></div>
  {#if !app.look}<button class="btn" onclick={() => (open = {})}><Icon name="plus" size={17} />Add a site</button>{/if}
</div>

{#if error}<p class="err" role="alert">{error}</p>{/if}

{#if all}
  {#if all.sites.length}
    <ul class="card rows">
      {#each all.sites as s (s.address)}
        <li>
          <div class="main">
            <b>{#if s.off || s.kind === "stream"}{s.address}{:else}<a href={s.url} target="_blank" rel="noreferrer">{s.address}</a>{/if}</b>
            <p>{goes(s)}</p>
          </div>
          <div class="tags">
            {#if s.off}<span class="tag">Off</span>
            {:else if s.url.startsWith("https") && s.certificate}<span class="tag good">Encrypted</span>
            {:else if s.url.startsWith("https")}<span class="tag wait">Waiting for the certificate</span>{/if}
            {#if !s.off && gone(s)}<span class="tag wait">App not connected</span>{/if}
            {#if s.login}<span class="tag">Login</span>{/if}
            {#if s.firewall}<span class="tag">Firewall</span>{/if}
            {#if s.allow.length}<span class="tag">Some networks only</span>{/if}
          </div>
          {#if !app.look}<button class="btn plain small" aria-label="Edit {s.address}" onclick={() => (open = s)}>Edit</button>{/if}
        </li>
      {/each}
    </ul>
  {:else}
    <div class="card empty"><h3>Put your first app on the internet</h3><p>Point a name such as app.example.com at this server, then add it here with the port your app listens on.</p></div>
  {/if}

  {#if all.tunnels?.length}
    <section class="part">
      <div class="head"><div><h2>Tunnels</h2><p>Machines that connect to this server, so that their apps can be reached.</p></div></div>
      <ul class="card rows">
        {#each all.tunnels as t (t.name)}
          <li><div class="main"><b>{t.name}</b></div>{#if t.up}<span class="tag good">Connected</span>{:else}<span class="tag wait">Not connected</span>{/if}</li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if all.others.length}
    <section class="part">
      <div class="head"><div><h2>From the server</h2><p>These come from the Nginrfile or from where your apps run. They are changed there.</p></div></div>
      <ul class="card rows">
        {#each all.others as s (s.address)}
          <li><div class="main"><b>{s.address}</b><p>{[...new Set(s.has)].join(", ")}</p></div><span class="tag">{from[s.from] ?? "Found by itself"}</span></li>
        {/each}
      </ul>
    </section>
  {/if}
{/if}

{#if open}<SiteForm old={open.address ? open : null} ways={all.balance ?? []} tunnels={all.tunnels} {saved} close={() => (open = null)} />{/if}

<style>
  .main a { color: var(--ink); text-decoration-color: var(--edge); }
  .err { margin-bottom: 16px; }
</style>
