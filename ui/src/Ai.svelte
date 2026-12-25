<script>
  import { untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import KeyForm from "./KeyForm.svelte";
  import NameForm from "./NameForm.svelte";
  import ProviderForm from "./ProviderForm.svelte";
  import { app, ask, named, num, time } from "./lib.svelte.js";
  let all = $state.raw(null);
  let health = $state({});
  let open = $state.raw(null);
  let error = $state("");
  let note = $state("");

  async function load(say) {
    note = say ?? "";
    try {
      all = await ask("GET", "/ai");
      error = "";
    } catch (e) {
      error = e.message;
      return;
    }
    for (const p of all.providers) {
      ask("POST", named("/ai/check", p.name)).then((v) => (health[p.name] = v), () => (health[p.name] = { failed: true }));
    }
  }
  $effect(() => {
    app.back;
    untrack(load);
  });
  let site = $derived(all?.sites[0]);
  // the one thing to do next stands out
  let next = $derived(!all?.providers.length ? "provider" : !all.keys.length && !all.public ? "key" : "");
  let models = $derived((all?.providers ?? []).flatMap((p) => (health[p.name]?.models ?? []).map((m) => `${p.name}/${m}`)));
  let choices = $derived([...(all?.models ?? []).map((m) => m.name), ...(all?.providers ?? []).map((p) => `${p.name}/*`), ...models]);
  const show = (what, old) => (open = { what, old: old ?? null });
  const close = () => (open = null);
  const tell = (p) => {
    const h = health[p.name];
    if (p.trouble) return ["bad", "Not set up"];
    if (!h) return ["", "Checking"];
    if (h.failed) return ["wait", "Could not check"];
    if (h.works) return ["good", `Works, ${h.models.length} models`];
    return h.works === false ? ["bad", "Refuses the key"] : ["wait", "Does not answer"];
  };
</script>

{#snippet edit(what, o)}
  {#if o.from !== "saved"}<span class="tag">Nginrfile</span>
  {:else if !app.look}<button class="btn plain small" aria-label="Edit {o.name}" onclick={() => show(what, o)}>Edit</button>{/if}
{/snippet}
{#snippet add(what, text)}
  {#if !app.look}<button class={["btn small", next !== what && "plain"]} onclick={() => show(what)}><Icon name="plus" size={15} />{text}</button>{/if}
{/snippet}

<div class="head">
  <div><h1>AI</h1><p>One address for all your models. The real keys stay here, and each app gets its own.</p></div>
</div>
{#if error}<p class="err top" role="alert">{error}</p>{/if}
{#if note}<p class="tag wait top" role="status">{note}</p>{/if}

{#if all}
  {#if !site}
    <div class="card pad note"><div><h3>No address yet</h3><p class="muted">Apps need an address to find your models. Add a site and choose AI models.</p></div><a class="btn" href="#sites">Go to sites</a></div>
  {/if}

  <section class="part first">
    <div class="head"><h2>Providers</h2>{@render add("provider", "Add a provider")}</div>
    {#if all.providers.length}
      <ul class="card rows">
        {#each all.providers as p (p.name)}
          {const [tone, text] = $derived(tell(p))}
          <li><div class="main"><b>{p.name}</b><p>{p.trouble ?? health[p.name]?.why ?? (p.hint ? `Key ends with ${p.hint}` : p.urls.join(", "))}</p></div>
            <div class="tags"><span class="tag {tone}">{text}</span></div>{@render edit("provider", p)}</li>
        {/each}
      </ul>
    {:else}
      <div class="card empty"><h3>Who should answer?</h3><p>Add Anthropic, OpenAI, OpenRouter or Ollama on your own machine. After that all their models are there.</p></div>
    {/if}
  </section>

  <section class="part">
    <div class="head"><h2>Keys for your apps</h2>{@render add("key", "Make a key")}</div>
    {#if all.keys.length}
      <ul class="card rows">
        {#each all.keys as k (k.name)}
          <li><div class="main"><b>{k.name}</b><p>{k.models.length ? k.models.join(", ") : "All models"}{k.hint ? `, ends with ${k.hint}` : ""}</p></div>
            <div class="use">
              {#each k.limits as l (l.limit)}
                <div title="Starts again in {time(l.seconds_left)}"><span>{num(l.used)} of {l.limit}</span><meter min="0" max={l.max} high={l.max * 0.8} value={l.used}>{l.used}</meter></div>
              {:else}<span class="tag">No limit</span>{/each}
            </div>{@render edit("key", k)}</li>
        {/each}
      </ul>
    {:else}
      <div class="card empty"><h3>{all.public ? "Everybody may ask" : "Nobody can ask yet"}</h3><p>{all.public ? "This is set to public in the Nginrfile, so no key is needed." : "Make one key for each app. If one gets out you remove only that one."}</p></div>
    {/if}
  </section>

  <section class="part">
    <div class="head"><div><h2>Names</h2><p>One name for several models. If the first does not answer, the next one does.</p></div>{@render add("name", "Add a name")}</div>
    {#if all.models.length}
      <ul class="card rows">
        {#each all.models as m (m.name)}
          <li><div class="main"><b>{m.name}</b><p>{m.targets.join(", then ")}</p></div>
            {#if m.trouble}<div class="tags"><span class="tag wait" title={m.trouble}>One is not set up</span></div>{/if}{@render edit("name", m)}</li>
        {/each}
      </ul>
    {:else}
      <div class="card empty"><p>Without one, apps ask for a model with its provider in front, such as openai/gpt-4o.</p></div>
    {/if}
  </section>

  {#if open?.what === "provider"}<ProviderForm old={open.old} known={all.known} saved={load} {close} />
  {:else if open?.what === "key"}<KeyForm old={open.old} {site} options={choices} saved={load} {close} />
  {:else if open?.what === "name"}<NameForm old={open.old} options={models} saved={load} {close} />{/if}
{/if}

<style>
  .first { margin-top: 0; }
  .top, .note { margin-bottom: 20px; }
  .note { display: flex; flex-wrap: wrap; gap: 14px; align-items: center; justify-content: space-between; }
  .use { display: grid; gap: 6px; font-size: 13.5px; }
  @media (max-width: 700px) { .use { order: 3; flex-basis: 100%; justify-items: start; } }
  .use div { display: grid; gap: 4px; min-width: 150px; }
  meter { width: 100%; height: 6px; border: 0; border-radius: 9px; background: var(--raise); overflow: hidden; appearance: none; }
  meter::-webkit-meter-inner-element { display: block; }
  meter::-webkit-meter-bar { height: 6px; border: 0; border-radius: 9px; background: var(--raise); }
  meter::-webkit-meter-optimum-value { background: var(--rust); }
  meter::-webkit-meter-suboptimum-value { background: var(--bad); }
  meter::-moz-meter-bar { background: var(--rust); }
</style>
