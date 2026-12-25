<script>
  import Copy from "./Copy.svelte";
  import Models from "./Models.svelte";
  import Modal from "./Modal.svelte";
  import { ask, named, words } from "./lib.svelte.js";
  let { old, site, options, saved, close } = $props();
  // svelte-ignore state_referenced_locally: a new form is made for each key
  const o = old ?? { name: "", limits: [], models: [] };
  let name = $state(o.name);
  let limit = $state(o.limits.map((l) => l.limit).join(", "));
  let only = $state([...o.models]);
  let key = $state("");

  async function run() {
    const r = await ask("POST", "/ai/keys", { name: name.trim(), limits: words(limit), models: $state.snapshot(only), change: !!old });
    if (old) return await saved();
    // it is shown only now, so nothing may come before it
    key = r.key;
    saved();
    return false;
  }
  async function remove() {
    await ask("DELETE", named("/ai/keys", old.name));
    await saved();
  }
</script>

{#if key}
  <Modal title="The key for {name}" save="I have copied it" {close}>
    <p class="muted">Copy it now. It is shown only this once.</p>
    <Copy text={key} />
    {#if site}
      <div class="field"><span>Apps that use OpenAI</span><Copy text={`OPENAI_BASE_URL=${site}/v1`} /></div>
      <div class="field"><span>Apps that use Anthropic</span><Copy text={`ANTHROPIC_BASE_URL=${site}`} /></div>
    {/if}
  </Modal>
{:else}
  <Modal title={old ? old.name : "Make a key"} save={old ? "Save" : "Make the key"} {run} remove={old && remove} {close}>
    {#if !old}<label class="field"><span>What is it for</span><input required placeholder="web" autocapitalize="off" spellcheck="false" bind:value={name} /></label>{/if}
    <label class="field"><span>Limit</span><input placeholder="No limit" autocapitalize="off" spellcheck="false" bind:value={limit} /><small>Tokens such as 1M/day, or requests such as 60r/m.</small></label>
    <div class="field"><label for="only">Only these models</label><Models id="only" many {options} placeholder="All, also the expensive ones" bind:value={only} /><small>Pick one or more, or type a name. Empty means all.</small></div>
  </Modal>
{/if}
