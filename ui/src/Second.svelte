<script>
  import Copy from "./Copy.svelte";
  import Modal from "./Modal.svelte";
  import { app, ask, session } from "./lib.svelte.js";
  import { qr } from "./qr.js";
  let { close, done } = $props();
  const off = app.second;
  let password = $state("");
  let code = $state("");
  let made = $state.raw(null);
  let picture = $derived(made ? qr(made.uri) : "");
  async function run() {
    if (made) await ask("POST", "/second", { code });
    else {
      const v = await ask("POST", "/second", { password });
      password = "";
      if (!off) {
        made = v;
        return false;
      }
    }
    await session();
    done(off ? "Your password is enough again." : "From now on you need a code to sign in. You are signed out everywhere else.");
  }
</script>

<Modal title={off ? "Remove your app" : "Add an authenticator app"} save={off ? "Remove it" : made ? "Turn it on" : "Next"} saving="Checking" {run} {close}>
  {#if made}
    <p>Scan this with an app such as Google Authenticator, Aegis or 1Password. Then type the code it shows.</p>
    {#if picture}<svg viewBox="-4 -4 49 49" role="img" aria-label="QR code with the key below"><path d={picture} /></svg>{/if}
    <div class="field"><span>Or type this key</span><Copy text={made.secret} /></div>
    <label class="field"><span>Code</span>
      <input inputmode="numeric" autocomplete="one-time-code" maxlength="7" required {@attach (e) => e.focus()} bind:value={code} /></label>
  {:else}
    <label class="field"><span>Your password</span><input type="password" autocomplete="current-password" required bind:value={password} />
      <small>{off ? "After that your password alone is enough." : "So that nobody else at your browser can do this."}</small></label>
  {/if}
</Modal>

<style>
  svg { width: 210px; height: 210px; justify-self: center; border-radius: 14px; background: #fff; shape-rendering: crispEdges; }
</style>
