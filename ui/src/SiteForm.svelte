<script>
  import Modal from "./Modal.svelte";
  import { ask, named, words } from "./lib.svelte.js";
  let { old, ways, saved, close } = $props();
  // svelte-ignore state_referenced_locally: a new form is made for each site
  const o = old ?? { address: "", kind: "proxy", to: [], allow: [], rate: "", login: null, firewall: false, off: false };
  let kind = $state(o.kind);
  let address = $state(o.address);
  let to = $state(o.to.join(", "));
  // a site that shares without saying how keeps that until somebody chooses
  const random = o.to.length > 1 && !o.balance;
  let balance = $state(random ? null : (o.balance ?? "smart"));
  let several = $derived(kind === "proxy" && ways.length > 0 && words(to).length > 1);
  let firewall = $state(o.firewall);
  let login = $state(!!o.login);
  let user = $state(o.login?.user ?? "");
  let password = $state("");
  let allow = $state(o.allow.join(", "));
  let rate = $state(o.rate ?? "");
  let on = $state(!o.off);
  const kinds = { proxy: "An app", redirect: "A redirect", ai: "AI models" };
  const shares = { smart: "Smart", round_robin: "In turns", sticky: "Same visitor, same copy" };

  async function run() {
    await ask("POST", "/sites", {
      address, kind, firewall, rate: rate.trim(), off: !on,
      to: kind === "ai" ? [] : kind === "redirect" ? [to.trim()] : words(to),
      // an older nginr does not know the word
      ...(several && { balance }),
      allow: words(allow),
      login: login ? { user: user.trim(), password } : null,
      ...(old && { was: old.address }),
    });
    await saved();
  }
  async function remove() {
    await ask("DELETE", named("/sites", old.address));
    await saved();
  }
</script>

<Modal title={old ? old.address : "Add a site"} save={old ? "Save" : "Add site"} {run} remove={old && remove} {close}>
  {#if old}
    <label class="check"><input type="checkbox" bind:checked={on} /><span><b>On</b><span>Off keeps everything here, but nobody gets an answer.</span></span></label>
  {:else}
    <fieldset class="field"><legend>What is it</legend>
      <div class="pick">{#each Object.entries(kinds) as [k, t] (k)}<button type="button" aria-pressed={kind === k} onclick={() => (kind = k)}>{t}</button>{/each}</div>
    </fieldset>
  {/if}
  <label class="field"><span>Address</span><input required placeholder="app.example.com" autocapitalize="off" spellcheck="false" bind:value={address} /><small>The name has to point at this server. The certificate comes by itself.</small></label>
  {#if kind === "proxy"}
    <label class="field"><span>Where the app runs</span><input required placeholder="localhost:3000" autocapitalize="off" spellcheck="false" bind:value={to} /><small>For several, put a comma between them.</small></label>
    {#if several}
      <fieldset class="field"><legend>How to share the requests</legend>
        <div class="pick">
          {#each ways.filter((w) => shares[w]) as w (w)}<button type="button" aria-pressed={balance === w} onclick={() => (balance = w)}>{shares[w]}</button>{/each}
          {#if random}<button type="button" aria-pressed={balance === null} onclick={() => (balance = null)}>At random</button>{/if}
        </div>
        {#if balance === "smart"}<small>Each goes to the copy that answers soonest.</small>{/if}
      </fieldset>
    {/if}
  {:else if kind === "redirect"}
    <label class="field"><span>Send visitors to</span><input required placeholder="https://example.com" autocapitalize="off" spellcheck="false" bind:value={to} /></label>
  {/if}
  <details open={!!(o.login || o.firewall || o.allow.length || o.rate)}>
    <summary>Protection</summary>
    <div class="more">
      <label class="check"><input type="checkbox" bind:checked={login} /><span><b>Ask for a login</b><span>The browser asks before anything is shown.</span></span></label>
      {#if login}
        <div class="two">
          <label class="field"><span>Name</span><input required autocomplete="off" autocapitalize="off" bind:value={user} /></label>
          <label class="field"><span>Password</span><input type="password" autocomplete="new-password" required={!o.login} placeholder={o.login ? "As it was" : ""} bind:value={password} /></label>
        </div>
      {/if}
      <label class="check"><input type="checkbox" bind:checked={firewall} /><span><b>Firewall</b><span>Stops requests that look like an attack. It can stop a good one too, so try your app after.</span></span></label>
      <div class="two">
        <label class="field"><span>Only these networks</span><input placeholder="Everybody" autocapitalize="off" spellcheck="false" bind:value={allow} /><small>Such as 10.0.0.0/8</small></label>
        <label class="field"><span>Limit for each visitor</span><input placeholder="No limit" autocapitalize="off" spellcheck="false" bind:value={rate} /><small>Such as 20r/s</small></label>
      </div>
    </div>
  </details>
</Modal>
