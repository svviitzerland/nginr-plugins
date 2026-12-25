<script>
  import Modal from "./Modal.svelte";
  import Secret from "./Secret.svelte";
  import { ask, named, titles, words } from "./lib.svelte.js";
  let { old, known, saved, close } = $props();
  const formats = { openai: "OpenAI", anthropic: "Anthropic", "openai anthropic": "Both" };
  const first = ["anthropic", "openai", "openrouter", "ollama"];
  // svelte-ignore state_referenced_locally: a new form is made for each provider
  const o = old ?? { name: "", kind: "anthropic", urls: [], format: ["openai"] };
  let kind = $state(o.kind ?? "other");
  let name = $state(o.name);
  let url = $state(o.usual ? "" : o.urls.join(", "));
  let format = $state(o.format.join(" "));
  let key = $state("");
  let all = $state(false);
  let own = $derived(kind === "other");
  let needs = $derived(known.find((k) => k.name === kind)?.needs_key);
  let shown = $derived([...known.map((k) => k.name).filter((k) => all || first.includes(k) || k === kind), "other"]);

  async function run() {
    const r = await ask("POST", "/ai/providers", {
      name: name.trim() || kind, kind: own ? null : kind, urls: words(url), key, keep: !!old,
      format: own ? format.split(" ") : [],
    });
    key = "";
    await saved(r.note);
  }
  async function remove() {
    await ask("DELETE", named("/ai/providers", old.name));
    await saved();
  }
</script>

<Modal title={old ? old.name : "Add a provider"} save={old ? "Save" : "Add"} saving="Checking" {run} remove={old && remove} {close}>
  {#if !old}
    <fieldset class="field"><legend>Who</legend>
      <div class="pick">
        {#each shown as k (k)}<button type="button" aria-pressed={kind === k} onclick={() => (kind = k)}>{titles[k] ?? k}</button>{/each}
        {#if !all}<button type="button" onclick={() => (all = true)}>More</button>{/if}
      </div>
    </fieldset>
  {/if}
  {#if own}
    {#if !old}<label class="field"><span>Name</span><input required placeholder="gpu" autocapitalize="off" spellcheck="false" bind:value={name} /></label>{/if}
    <label class="field"><span>Address</span><input required placeholder="http://10.0.0.5:8000" autocapitalize="off" spellcheck="false" bind:value={url} /></label>
    <fieldset class="field"><legend>It speaks like</legend>
      <div class="pick">{#each Object.entries(formats) as [k, t] (k)}<button type="button" aria-pressed={format === k} onclick={() => (format = k)}>{t}</button>{/each}</div>
      <small>Most servers of your own speak like OpenAI.</small>
    </fieldset>
  {/if}
  {#if needs || own}
    <label class="field"><span>{old ? "New key" : "Key"}</span><Secret bind:value={key} required={needs && !old} placeholder={old?.hint ? `Leave empty to keep the one that ends with ${old.hint}` : own ? "None" : ""} /><small>It is checked and encrypted. Nobody can read it here again.</small></label>
  {:else}
    <p class="muted">Ollama needs no key. nginr looks for it at localhost:11434.</p>
  {/if}
  {#if !own}
    <details><summary>Another {old ? "address" : "name or address"}</summary>
      <div class="more">
        {#if !old}<label class="field"><span>Name</span><input placeholder={kind} autocapitalize="off" spellcheck="false" bind:value={name} /><small>For a second account at the same provider.</small></label>{/if}
        <label class="field"><span>Address</span><input placeholder="The usual one" autocapitalize="off" spellcheck="false" bind:value={url} />{#if old}<small>With another address the key is needed again.</small>{/if}</label>
      </div>
    </details>
  {/if}
</Modal>
