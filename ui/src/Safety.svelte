<script>
  import { untrack } from "svelte";
  import Remove from "./Remove.svelte";
  import { app, ask, named, num, time } from "./lib.svelte.js";
  let s = $state.raw(null);
  let error = $state("");
  let failed = $state("");
  const load = () => ask("GET", "/state").then((v) => ([s, failed] = [v, ""]), (e) => (failed = e.message));
  let plugins = $state.raw(null);
  $effect(() => {
    app.back;
    untrack(load);
    ask("GET", "/plugins").then((v) => (plugins = v), () => {});
    // bans end by themselves
    const t = setInterval(() => !document.hidden && app.in && !app.lost && load(), 5000);
    return () => clearInterval(t);
  });
  async function act(f) {
    error = "";
    try {
      await f();
    } catch (e) {
      error = e.message;
    }
    await load();
  }
  const kinds = { firewall: "Stopped by the firewall", rate: "Asked for too much", bans: "Visitors banned", crowdsec: "On the CrowdSec list" };
</script>

<div class="head"><div><h1>Safety</h1><p>Who was kept out, and which names are encrypted.</p></div></div>
{#if error || failed}<p class="err" role="alert">{error || failed}</p>{/if}

{#if s}
  <dl class="card pad">
    {#each Object.entries(kinds) as [k, t] (k)}<div><dt>{t}</dt><dd class="num">{num(s.blocked[k])}</dd></div>{/each}
  </dl>

  <section class="part">
    <div class="head"><h2>Banned right now</h2></div>
    {#if s.bans.length}
      <ul class="card rows">
        {#each s.bans as b (b.client)}
          <li><div class="main"><b>{b.client}</b><p>For {time(b.seconds_left)} more</p></div>{#if !app.look}<div class="do"><Remove what={b.client} label="Let in" sure="Let in" run={() => act(() => ask("DELETE", named("/bans", b.client)))} /></div>{/if}</li>
        {/each}
      </ul>
    {:else}<div class="card empty"><p>Nobody. A site with <code>ban</code> in the Nginrfile keeps those out who misbehave.</p></div>{/if}
  </section>

  <section class="part">
    <div class="head"><h2>Certificates</h2></div>
    {#if s.certificates.length}
      <div class="card pad tags">{#each s.certificates as c (c)}<span class="tag good">{c}</span>{/each}</div>
    {:else}<div class="card empty"><p>None yet. They come with the first site that has a name of its own.</p></div>{/if}
  </section>
{/if}

{#if plugins}
  <section class="part">
    <div class="head"><div><h2>Plugins</h2><p>They are added and removed on the server only, so that a stolen login can not put new code there.</p></div></div>
    <ul class="card rows">
      {#each plugins.plugins as p (p.name)}
        <li><div class="main"><b>{p.name}</b><p>{p.trouble ?? p.about}</p>
          {#if !p.trouble}<p>{p.sites.length ? `Used by ${p.sites.join(", ")}.` : "Not used yet."} {p.hosts.length ? `It can reach ${p.hosts.join(", ").replace("{issuer}", "your login provider")}.` : "It can reach no other server."}</p>{/if}</div>
          {#if p.trouble}<span class="tag bad">Can not be used</span>{:else if p.newer}<span class="tag wait">{p.newer} is out</span>{:else}<span class="tag">{p.version}</span>{/if}</li>
      {/each}
    </ul>
    {#if plugins.more.length}
      <details class="more"><summary>There are {plugins.more.length} more</summary>
        <ul class="card rows">{#each plugins.more as p (p.name)}<li><div class="main"><b>{p.name}</b><p>{p.about}</p></div><code>nginr add {p.name}</code></li>{/each}</ul>
      </details>
    {/if}
  </section>
{/if}

<style>
  .more { display: block; margin: 16px 0 0 24px; }
  .more ul { margin-left: -24px; }
  .err { margin-bottom: 16px; }
  dl { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 14px 48px; }
  dl div { display: flex; justify-content: space-between; gap: 16px; }
  dt { color: var(--soft); }
  dd { font-weight: 650; }
</style>
