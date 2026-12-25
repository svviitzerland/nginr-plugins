<script>
  import Icon from "./Icon.svelte";
  import Models from "./Models.svelte";
  import Modal from "./Modal.svelte";
  import { ask, named } from "./lib.svelte.js";
  let { old, options, saved, close } = $props();
  // svelte-ignore state_referenced_locally: a new form is made for each name
  const o = old ?? { name: "", targets: ["", ""] };
  let name = $state(o.name);
  let targets = $state([...o.targets]);
  async function run() {
    await ask("POST", "/ai/models", { name: name.trim(), targets: targets.map((t) => t.trim()).filter(Boolean) });
    await saved();
  }
  async function remove() {
    await ask("DELETE", named("/ai/models", old.name));
    await saved();
  }
</script>

<Modal title={old ? old.name : "Add a name"} save={old ? "Save" : "Add"} {run} remove={old && remove} {close}>
  {#if !old}<label class="field"><span>Name</span><input required placeholder="smart" autocapitalize="off" spellcheck="false" bind:value={name} /><small>Apps ask for this as if it was a model.</small></label>{/if}
  <fieldset class="field"><legend>Models, the first one that answers counts</legend>
    {#each targets as _, i (i)}
      <div class="line">
        <Models {options} required={i === 0} label="Model {i + 1}" placeholder={i ? "openrouter/openai/gpt-4o" : "anthropic/claude-opus-5-6"} bind:value={targets[i]} />
        {#if i}
          <button class="icon" type="button" aria-label="Move model {i + 1} up" title="Move up" onclick={() => ([targets[i - 1], targets[i]] = [targets[i], targets[i - 1]])}><Icon name="up" size={18} /></button>
          <button class="icon" type="button" aria-label="Take model {i + 1} out" title="Take out" onclick={() => targets.splice(i, 1)}><Icon name="close" size={18} /></button>
        {/if}
      </div>
    {/each}
    {#if targets.length < 8}<div><button class="btn plain small" type="button" onclick={() => targets.push("")}><Icon name="plus" size={15} />One more</button></div>{/if}
  </fieldset>
</Modal>

<style>
  .line { display: flex; gap: 2px; align-items: center; margin-bottom: 2px; }
</style>
