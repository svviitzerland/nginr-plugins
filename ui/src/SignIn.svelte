<script>
  import Copy from "./Copy.svelte";
  import { app, ask, session } from "./lib.svelte.js";
  let user = $state("admin");
  let password = $state("");
  let code = $state("");
  let more = $state(false);
  let error = $state("");
  let busy = $state(false);
  async function go(e) {
    e.preventDefault();
    [busy, error] = [true, ""];
    try {
      await ask("POST", "/login", { user, password, code });
      await session();
    } catch (x) {
      // the password was right, and the first time there is nothing to complain about
      if (!x.code || more) error = x.message;
      more = !!x.code;
    }
    [busy, code] = [false, ""];
    if (!more) password = "";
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
      {#if more}
        <label class="field"><span>Code</span>
          <input inputmode="numeric" autocomplete="one-time-code" maxlength="7" required {@attach (e) => e.focus()} bind:value={code} />
          <small>Your authenticator app shows it.</small>
        </label>
      {/if}
      {#if error}<p class="err" role="alert">{error}</p>{/if}
      <button class="btn" disabled={busy}>{busy ? "Checking" : "Sign in"}</button>
    </form>
    <p class="muted">{#if more}Lost your phone? Run <code>nginr ui password --no-app</code> on the server.{:else}Forgotten? Run <code>nginr ui password</code> on the server.{/if}</p>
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
