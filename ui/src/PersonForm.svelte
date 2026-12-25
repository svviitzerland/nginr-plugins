<script>
  import Modal from "./Modal.svelte";
  import { ask, named } from "./lib.svelte.js";
  let { old, saved, close } = $props();
  // svelte-ignore state_referenced_locally: a new form is made for each user
  const o = old ?? { name: "", look: true };
  let name = $state(o.name);
  let look = $state(o.look);
  let password = $state("");
  async function run() {
    await ask("POST", "/people", { name: name.trim(), password, look, new: !old });
    await saved();
  }
  async function remove() {
    await ask("DELETE", named("/people", old.name));
    await saved();
  }
</script>

<Modal title={old ? old.name : "Add a user"} save={old ? "Save" : "Add user"} {run} remove={old && remove} {close}>
  {#if !old}<label class="field"><span>Name</span><input required autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={name} /></label>{/if}
  <fieldset class="field"><legend>What they may do</legend>
    <div class="pick">
      <button type="button" aria-pressed={look} onclick={() => (look = true)}>Only look</button>
      <button type="button" aria-pressed={!look} onclick={() => (look = false)}>Change everything</button>
    </div>
    <small>{look ? "They see traffic, sites and limits, and can change nothing but their password." : "Sites, AI keys and other users too. Give this only to somebody you trust with the server."}</small>
  </fieldset>
  <label class="field"><span>{old ? "New password" : "Password"}</span><input type="password" autocomplete="new-password" minlength="12" maxlength="72" required={!old} placeholder={old ? "As it was" : ""} bind:value={password} /><small>12 letters or more. They can change it after the first login.</small></label>
  {#if old}<p class="muted">After a change they have to sign in again.</p>{/if}
</Modal>
