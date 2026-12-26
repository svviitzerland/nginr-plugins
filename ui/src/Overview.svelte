<script module>
  // stays while other pages are open
  let past = [];
  let last = null;
  let turn = 0;
</script>

<script>
  import Apps from "./Apps.svelte";
  import More from "./More.svelte";
  import { app, ask, num, time } from "./lib.svelte.js";

  const EVERY = 2000;
  const KEEP = 180000;
  const FEW = 3;
  const SHORT = 10;
  let now = $state.raw(null);
  let line = $state.raw(past);
  let ai = $state.raw(null);

  let busy = false;
  async function look() {
    if (busy) return;
    busy = true;
    await sample(++turn);
    busy = false;
  }
  async function sample(mine) {
    let s;
    try {
      s = await ask("GET", "/state");
    } catch {
      if (mine === turn) last = null;
      return;
    }
    // this page was opened again and has asked anew
    if (mine !== turn) return;
    const at = performance.now();
    // a restart begins at zero again
    if (last && s.requests >= last.s.requests) {
      const rate = ((s.requests - last.s.requests) * 1000) / (at - last.at);
      past = [...past, { at, rate }].filter((v) => at - v.at < KEEP);
      line = past;
    }
    last = { s, at };
    now = s;
  }
  $effect(() => {
    look();
    ask("GET", "/ai").then((v) => (ai = v), () => {});
    const t = setInterval(() => !document.hidden && app.in && look(), EVERY);
    return () => clearInterval(t);
  });

  // also one that has never answered, and is given another try every few seconds
  // tcp has no time to an answer and counts only what got through, http counts every try and
  // notes the time of some
  const never = (u) => u.fails > 0 && !u.last_latency_ms && u.answer_ms == null && (u.address.startsWith("http") ? u.fails >= u.total_requests : !u.total_requests);
  const dead = (u) => !u.healthy || u.passive_down || never(u);
  let down = $derived(now?.upstreams.filter(dead) ?? []);
  let locked = $derived(ai?.providers.filter((p) => p.trouble) ?? []);
  const bare = (s) => s.replaceAll("http://", "").replaceAll("https://", "").replace(/^unix\/(?=\/)/, "");
  let every = $state(false);
  let sites = $derived(
    (now?.sites ?? [])
      .filter((s) => !s.name.startsWith("redirect "))
      .map((s) => ({ name: bare(s.name), all: s.status.reduce((a, b) => a + b, 0), bad: s.status[5], ms: s.micros / 1000 }))
      .sort((a, b) => b.all - a.all),
  );
  let blocked = $derived(now ? Object.values(now.blocked).reduce((a, b) => a + b, 0) : 0);
  let top = $derived(Math.max(1, ...line.map((v) => v.rate)));
  // by the clock, since nobody asks while the page is hidden
  let span = $derived(line.length > 1 ? line.at(-1).at - line[0].at : 0);
  let points = $derived(line.map((v) => `${((v.at - line[0].at) / (span || 1)) * 600},${116 - (v.rate / top) * 104}`));
</script>

{#if now}
  <div class="head">
    <div>
      <h1>{down.length ? `${down.length} ${down.length === 1 ? "app does" : "apps do"} not answer` : locked.length ? "An AI provider needs you" : "No problems"}</h1>
      <p>nginr {now.version}</p>
    </div>
  </div>

  {#if down.length || locked.length}
    <ul class="card rows alarm">
      {#each down.slice(0, FEW) as u (u.address)}
        <li><div class="main"><b>{bare(u.address)}</b><p>nginr can not reach it. Is the app running?</p></div><span class="tag bad">Down</span></li>
      {/each}
      {#if down.length > FEW}<li class="muted">{down.length - FEW} more below</li>{/if}
      {#each locked as p (p.name)}
        <li><div class="main"><b>{p.name}</b><p>{p.trouble}</p></div><a class="btn plain small" href="#ai">Fix it</a></li>
      {/each}
    </ul>
  {/if}

  <section class="card live" aria-label="Traffic">
    <div class="chart">
      <h2>{num(Math.round(line.at(-1)?.rate ?? 0))} <span class="muted">requests a second</span></h2>
      <svg viewBox="0 0 600 120" preserveAspectRatio="none" role="img" aria-label="Requests a second, at most {num(top)}">
        {#if points.length > 1}
          <polygon points="{points[0].split(',')[0]},120 {points.join(' ')} 600,120" />
          <polyline points={points.join(" ")} />
        {/if}
      </svg>
      <p class="muted">{line.length > 1 ? `The last ${time(span / 1000)}, up to ${num(Math.ceil(top))}` : "Watching"}</p>
    </div>
    <dl>
      <div><dt>Open connections</dt><dd class="num">{num(now.active)}</dd></div>
      <div><dt>Requests since the start</dt><dd class="num">{num(now.requests)}</dd></div>
      <div><dt>Server errors</dt><dd class={["num", now.status[5] > 0 && "bad"]}>{num(now.status[5])}</dd></div>
      <div><dt>Kept out</dt><dd class="num">{num(blocked)}</dd></div>
      <div><dt>Answered from the cache</dt><dd class="num">{num(now.cache.hits)}</dd></div>
    </dl>
  </section>

  {#if now.upstreams.length}<Apps apps={now.upstreams} {dead} {bare} />{/if}

  <section class="part">
    <div class="head"><h2>Your sites</h2><a class="btn plain small" href="#sites">All sites</a></div>
    <div class="card list">
      <table>
        <thead><tr><th>Site</th><th>Requests</th><th>Errors</th><th>Time on average</th></tr></thead>
        <tbody>
          {#each every ? sites : sites.slice(0, SHORT) as s (s.name)}
            <tr><td>{s.name}</td><td class="num" data-name="Requests">{num(s.all)}</td><td class={["num", s.bad && "bad"]} data-name="Errors">{num(s.bad)}</td><td class="num" data-name="Time">{s.all ? `${num(s.ms / s.all)} ms` : ""}</td></tr>
          {/each}
        </tbody>
      </table>
      {#if sites.length > SHORT}<More count={sites.length} bind:all={every} />{/if}
    </div>
  </section>

  {#if now.tokens.length}
    <section class="part">
      <div class="head"><h2>AI since the start</h2></div>
      <div class="card scroll">
        <table>
          <thead><tr><th>Key</th><th>Answered by</th><th>Requests</th><th>Tokens in</th><th>Tokens out</th></tr></thead>
          <tbody>
            {#each now.tokens as t (`${t.key} ${t.model} ${t.target}`)}
              <tr><td>{t.key || "no key"}</td><td>{t.target}</td><td class="num">{num(t.requests)}</td><td class="num">{num(t.input)}</td><td class="num">{num(t.output)}</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  {/if}
{/if}

<style>
  .alarm { margin-bottom: 16px; }
  .live { display: grid; grid-template-columns: 1fr 300px; gap: 12px 36px; padding: 24px; }
  .live h2 { font-size: 24px; }
  .live h2 span { font-size: 15px; font-weight: 500; letter-spacing: 0; }
  svg { display: block; width: 100%; height: 132px; margin: 12px 0 8px; border-radius: 12px; }
  polyline { fill: none; stroke: var(--rust); stroke-width: 2; vector-effect: non-scaling-stroke; stroke-linejoin: round; }
  polygon { fill: color-mix(in srgb, var(--rust) 16%, transparent); }
  dl { display: grid; align-content: center; gap: 13px; }
  dl div { display: flex; justify-content: space-between; gap: 12px; }
  dt { color: var(--muted); }
  dd { font-weight: 650; }
  .bad { color: var(--bad); font-weight: 650; }
  .scroll { overflow-x: auto; padding: 10px 0; }
  table { width: 100%; border-collapse: collapse; }
  th { color: var(--muted); font-weight: 550; font-size: 13.5px; }
  th, td { padding: 9px 24px; text-align: right; white-space: nowrap; }
  th:first-child, td:first-child { text-align: left; }
  tbody td:first-child { font-weight: 580; }
  @media (max-width: 760px) { .live { grid-template-columns: 1fr; } th, td { padding: 9px 18px; } }
</style>
