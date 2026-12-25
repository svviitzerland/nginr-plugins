<script>
  import Copy from "./Copy.svelte";
  import { app, ask, session } from "./lib.svelte.js";
  let user = $state("admin");
  let password = $state("");
  let error = $state("");
  let busy = $state(false);
  async function go(e) {
    e.preventDefault();
    [busy, error] = [true, ""];
    try {
      await ask("POST", "/login", { user, password });
      await session();
    } catch (x) {
      error = x.message;
    }
    [busy, password] = [false, ""];
  }
</script>

<main>
  <img src="/favicon.svg" alt="" width="42" height="46" />
  {#if app.ready}
    <h1>Sign in to nginr</h1>
    <form onsubmit={go}>
      <label class="field"><span>Name</span><input autocomplete="username" autocapitalize="off" spellcheck="false" required bind:value={user} /></label>
      <label class="field"><span>Password</span>
        <!-- svelte-ignore a11y_autofocus -->
        <input type="password" autocomplete="current-password" required autofocus bind:value={password} />
      </label>
      {#if error}<p class="err" role="alert">{error}</p>{/if}
      <button class="btn" disabled={busy}>{busy ? "Checking" : "Sign in"}</button>
    </form>
    <p class="muted">Forgotten? Run <code>nginr ui password</code> on the server.</p>
  {:else}
    <h1>Set a password first</h1>
    <p class="muted">Only somebody on the server can do that. Run this there.</p>
    <Copy text="nginr ui password" />
    <button class="btn" onclick={() => session().catch(() => {})}>I have done it</button>
  {/if}
</main>

<style>
  main { display: grid; gap: 18px; width: min(360px, 100% - 40px); margin: 0 auto; padding-top: max(48px, 20vh); }
  form { display: grid; gap: 14px; }
  .btn { min-height: 46px; }
</style>
