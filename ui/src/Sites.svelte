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
  const saved = async () => {
    await load();
    // a new certificate takes a few seconds
    setTimeout(load, 6000);
  };
  const from = { config: "Nginrfile", docker: "Container", kubernetes: "Kubernetes", nomad: "Nomad" };
  const goes = (s) => (s.kind === "ai" ? "Your AI providers" : s.kind === "redirect" ? `Sends visitors to ${s.to[0]}` : s.to.join(", "));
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
            <b>{#if s.off}{s.address}{:else}<a href={s.url} target="_blank" rel="noreferrer">{s.address}</a>{/if}</b>
            <p>{goes(s)}</p>
          </div>
          <div class="tags">
            {#if s.off}<span class="tag">Off</span>
            {:else if s.url.startsWith("https") && s.certificate}<span class="tag good">Encrypted</span>
            {:else if s.url.startsWith("https")}<span class="tag wait">Waiting for the certificate</span>{/if}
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

{#if open}<SiteForm old={open.address ? open : null} ways={all.balance ?? []} {saved} close={() => (open = null)} />{/if}

<style>
  .main a { color: var(--ink); text-decoration-color: var(--edge); }
  .err { margin-bottom: 16px; }
</style>
