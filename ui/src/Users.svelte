<script>
  import { untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import PersonForm from "./PersonForm.svelte";
  import Second from "./Second.svelte";
  import { app, ask } from "./lib.svelte.js";
  let all = $state.raw([]);
  let open = $state.raw(null);
  let error = $state("");
  let failed = $state("");
  let before = $state("");
  let next = $state("");
  let told = $state("");
  let busy = $state(false);
  let asks = $state(false);
  let news = $state("");
  async function load() {
    if (app.look) return;
    try {
      all = (await ask("GET", "/people")).people;
      failed = "";
    } catch (e) {
      failed = e.message;
    }
  }
  $effect(() => {
    app.back;
    untrack(load);
  });
  async function change(e) {
    e.preventDefault();
    [busy, error, told] = [true, "", ""];
    try {
      await ask("POST", "/password", { old: before, new: next });
      told = "It is changed. You are signed out everywhere else.";
      [before, next] = ["", ""];
    } catch (x) {
      error = x.message;
    }
    busy = false;
  }
</script>

<div class="head">
  <div><h1>Users</h1><p>{app.look ? "You may look at everything here and change nothing." : "Give everybody a login of their own. The log of nginr says who changed what."}</p></div>
  {#if !app.look}<button class="btn" onclick={() => (open = {})}><Icon name="plus" size={17} />Add a user</button>{/if}
</div>

{#if failed}<p class="err" role="alert">{failed}</p>{/if}
{#if all.length}
  <ul class="card rows">
    {#each all as p (p.name)}
      <li><div class="main"><b>{p.name}</b><p>{p.look ? "Only looks" : "Changes everything"}{p.second ? ", signs in with a code" : ""}</p></div>
        {#if p.name === app.name}<span class="tag">You</span>{:else}<button class="btn plain small" aria-label="Edit {p.name}" onclick={() => (open = p)}>Edit</button>{/if}</li>
    {/each}
  </ul>
{/if}

<section class="part">
  <div class="head"><h2>Your password</h2></div>
  <form class="card form" onsubmit={change}>
    <div class="two">
      <label class="field"><span>The old one</span><input type="password" autocomplete="current-password" required bind:value={before} /></label>
      <label class="field"><span>The new one</span><input type="password" autocomplete="new-password" minlength="12" maxlength="72" required bind:value={next} /><small>12 letters or more.</small></label>
    </div>
    {#if error}<p class="err" role="alert">{error}</p>{/if}
    {#if told}<p class="good" role="status">{told}</p>{/if}
    <div class="end"><button class="btn plain" disabled={busy}>Change it</button></div>
  </form>
</section>

{#if app.second !== undefined}
  <section class="part">
    <div class="head"><h2>Authenticator app</h2></div>
    <div class="card form">
      <p>{app.second ? "You need a code of your app to sign in." : "With a code of an app on your phone, a stolen password is not enough."}</p>
      {#if news}<p class="good" role="status">{news}</p>{/if}
      <div class="end"><button class="btn plain" onclick={() => (asks = true)}>{app.second ? "Remove it" : "Add an app"}</button></div>
    </div>
  </section>
{/if}

{#if asks}<Second close={() => (asks = false)} done={(t) => ((news = t), load())} />{/if}
{#if open}<PersonForm old={open.name ? open : null} saved={load} close={() => (open = null)} />{/if}

<style>
  .good { color: var(--good); font-weight: 600; }
</style>
