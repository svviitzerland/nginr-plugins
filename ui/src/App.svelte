<script>
  import Ai from "./Ai.svelte";
  import Icon from "./Icon.svelte";
  import Overview from "./Overview.svelte";
  import Safety from "./Safety.svelte";
  import SignIn from "./SignIn.svelte";
  import Users from "./Users.svelte";
  import Sites from "./Sites.svelte";
  import { app, ask, session } from "./lib.svelte.js";

  const pages = { overview: ["Overview", Overview], sites: ["Sites", Sites], ai: ["AI", Ai], safety: ["Safety", Safety], users: ["Users", Users] };
  const themes = ["auto", "light", "dark"];
  const icons = { auto: "auto", light: "sun", dark: "moon" };
  let theme = $state(document.documentElement.dataset.theme ?? "auto");
  let failed = $state("");
  let stuck = $state("");
  let Page = $derived(pages[app.page][1]);

  function turn() {
    theme = themes[(themes.indexOf(theme) + 1) % 3];
    if (theme === "auto") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = theme;
    try {
      localStorage.setItem("theme", theme);
    } catch {}
  }
  async function out() {
    stuck = "";
    try {
      await ask("POST", "/logout");
      app.in = false;
    } catch (e) {
      // a session that is over is as good as signed out
      if (app.in) stuck = `You are still signed in. ${e.message}`;
    }
  }
  const start = () => {
    failed = "";
    session().catch((e) => (failed = e.message));
  };
  start();
  // Overview asks all the time, the other pages do not
  $effect(() => {
    if (!app.lost || !app.in) return;
    const t = setInterval(() => session().catch(() => {}), 3000);
    return () => clearInterval(t);
  });
  $effect(() => {
    document.title = app.in ? `${pages[app.page][0]} | nginr` : "Sign in | nginr";
  });
</script>

{#snippet look()}
  <button class="icon" type="button" onclick={turn} aria-label="Colours: {theme}. Change them" title="Colours: {theme}"><Icon name={icons[theme]} /></button>
{/snippet}

{#if failed}
  <main class="page"><div class="card empty stop"><h3>{failed}</h3><button class="btn" onclick={start}>Try again</button></div></main>
{:else if app.in}
  <header>
    <div class="bar">
      <a class="brand" href="#overview"><img src="/favicon.svg" alt="" width="22" height="24" /><span>nginr</span></a>
      <nav aria-label="Pages">
        {#each Object.entries(pages) as [id, [title]] (id)}
          <a href="#{id}" aria-current={app.page === id ? "page" : undefined}><span class="pic"><Icon name={id} size={22} /></span>{title}</a>
        {/each}
      </nav>
      <div class="right">
        {@render look()}
        <button class="icon" type="button" onclick={out} aria-label="Sign out" title="Sign out {app.name}"><Icon name="out" /></button>
      </div>
    </div>
  </header>
  <main class="page" tabindex="-1">
    {#if stuck}<p class="err lost" role="alert">{stuck}</p>{/if}
    {#if app.lost}<p class="err lost" role="alert">The server does not answer. This page tries again by itself.</p>{/if}
    <Page />
  </main>
{:else if app.in === false}
  <div class="corner">{@render look()}</div>
  <SignIn />
{/if}

<style>
  header { position: sticky; top: 12px; z-index: 5; padding: 0 12px; margin-top: 12px; }
  .bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; max-width: 1056px; margin: 0 auto; min-height: 56px; padding: 6px 8px 6px 20px; border-radius: 99px; background: var(--panel); box-shadow: 0 12px 30px -14px rgb(40 20 5 / 0.35); }
  .brand { display: flex; align-items: center; gap: 9px; color: var(--ink); font-weight: 750; font-size: 19px; letter-spacing: -0.03em; text-decoration: none; }
  nav { display: flex; gap: 2px; }
  nav a { padding: 9px 15px; border-radius: 99px; color: var(--soft); font-weight: 580; text-decoration: none; line-height: 1.3; transition: background-color 0.15s; }
  nav a:hover { color: var(--ink); background: var(--raise); }
  nav a[aria-current] { color: var(--ink); background: var(--raise); }
  .right { display: flex; }
  .corner { position: fixed; top: 16px; right: 16px; }
  .lost { margin-top: 20px; }
  main:focus { outline: none; }
  .stop { margin-top: 18vh; }
  .pic { display: none; }
  @media (max-width: 700px) {
    header { position: static; }
    .bar { background: none; box-shadow: none; padding: 0 0 0 6px; min-height: 44px; }
    nav { position: fixed; z-index: 5; inset: auto 0 0; justify-content: space-around; gap: 0; padding: 7px 6px max(7px, env(safe-area-inset-bottom)); background: var(--panel); border-radius: 20px 20px 0 0; box-shadow: 0 -10px 30px -12px rgb(40 20 5 / 0.35); }
    nav a, nav a:hover, nav a[aria-current] { flex: 1; display: grid; justify-items: center; gap: 3px; padding: 2px 0; background: none; font-size: 12px; }
    nav a { color: var(--muted); }
    .pic { display: grid; place-items: center; width: 54px; height: 30px; border-radius: 99px; }
    nav a[aria-current] .pic { background: var(--raise); color: var(--link); }
  }
</style>
