<script>
  import Icon from "./Icon.svelte";
  // A field that finds models while one types. `value` is a text, or a list with `many`.
  let { value = $bindable(), options, many = false, id, placeholder = "", required = false, label } = $props();
  const list = $props.id();
  const MOST = 60;
  let text = $state("");
  let open = $state(false);
  let at = $state(-1);
  // what is in the field already does not narrow the list, only what is typed now
  let typing = $state(false);
  let field;
  let input;
  let box = $state();
  let typed = $derived(many ? text : value);
  let found = $derived.by(() => {
    const parts = (typing || many ? typed : "").toLowerCase().split(/\s+/).filter(Boolean);
    const left = many ? options.filter((o) => !value.includes(o)) : options;
    return left.filter((o) => parts.every((p) => o.toLowerCase().includes(p)));
  });
  let shown = $derived(found.slice(0, MOST));

  // It is above everything, also above the edge of the window it belongs to.
  $effect(() => {
    if (!open || !box || !shown.length) return;
    const r = field.getBoundingClientRect();
    const below = innerHeight - r.bottom - 16;
    const up = below < 190 && r.top > below;
    box.style.left = `${r.left}px`;
    box.style.width = `${r.width}px`;
    box.style.maxHeight = `${Math.min(264, up ? r.top - 16 : below)}px`;
    box.style.top = up ? "auto" : `${r.bottom + 6}px`;
    box.style.bottom = up ? `${innerHeight - r.top + 6}px` : "auto";
    box.showPopover();
  });
  $effect(() => {
    if (at >= 0) box?.children[at]?.scrollIntoView({ block: "nearest" });
  });
  $effect(() => {
    if (!open) return;
    const away = (e) => !box?.contains(e.target) && (open = false);
    addEventListener("scroll", away, true);
    addEventListener("resize", away);
    return () => (removeEventListener("scroll", away, true), removeEventListener("resize", away));
  });

  function take(o) {
    if (many) {
      for (const w of o.split(/[\s,]+/)) if (w && !value.includes(w)) value.push(w);
      text = "";
    } else {
      value = o;
      open = typing = false;
    }
    at = -1;
    input.focus();
  }
  function type() {
    [open, at, typing] = [true, -1, true];
    if (many && /[\s,]$/.test(text) && text.replaceAll(",", "").trim()) take(text);
  }
  function key(e) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) return void (open = true);
      const n = shown.length;
      if (n) at = e.key === "ArrowDown" ? (at + 1) % n : (at <= 0 ? n : at) - 1;
    } else if (e.key === "Enter" && ((open && at >= 0) || (many && text.trim()))) {
      e.preventDefault();
      take(open && at >= 0 ? shown[at] : text);
    } else if (e.key === "Escape" && open) {
      e.preventDefault();
      e.stopPropagation();
      open = false;
    } else if (e.key === "Backspace" && many && !text) value.pop();
  }
  function leave() {
    open = typing = false;
    if (many && text.trim()) (value.push(...text.split(/[\s,]+/).filter((w) => w && !value.includes(w))), (text = ""));
  }
</script>

<div class={["field-box", many && "many"]} bind:this={field}>
  {#if many}
    {#each value as v, i (v)}
      <span class="chip">{v}<button type="button" aria-label="Take {v} out" onclick={() => (value.splice(i, 1), input.focus())}><Icon name="close" size={13} /></button></span>
    {/each}
  {/if}
  <input {id} bind:this={input} bind:value={() => typed, (v) => (many ? (text = v) : (value = v))} role="combobox" aria-label={label} aria-expanded={open && shown.length > 0} aria-controls={list}
    aria-autocomplete="list" aria-activedescendant={open && at >= 0 ? `${list}-${at}` : undefined} autocomplete="off" autocapitalize="off" spellcheck="false"
    {required} placeholder={many && value.length ? "" : placeholder} oninput={type} onclick={() => (open = true)} onkeydown={key} onblur={leave} />
  <span class="arrow"><Icon name="down" size={17} /></span>
</div>
{#if open && shown.length}
  <!-- svelte-ignore a11y_interactive_supports_focus, a11y_click_events_have_key_events: the field keeps the focus and has the keys -->
  <div class="list" popover="manual" id={list} role="listbox" aria-label="Models" tabindex="-1" bind:this={box} onmousedown={(e) => e.preventDefault()}>
    {#each shown as o, i (o)}
      <div class="one" role="option" id="{list}-{i}" aria-selected={i === at} tabindex="-1" onclick={() => take(o)}>
        <span>{o}</span>{#if o.endsWith("/*")}<small>all of them</small>{/if}
      </div>
    {/each}
    {#if found.length > MOST}<p>{found.length - MOST} more, type to find them</p>{/if}
  </div>
{/if}

<style>
  .field-box { position: relative; flex: 1; min-width: 0; }
  .field-box input { padding-right: 40px; }
  .arrow { position: absolute; right: 13px; top: 0; height: 44px; display: grid; place-items: center; color: var(--muted); pointer-events: none; }
  .many { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; min-height: 44px; padding: 5px 40px 5px 6px; border: 1px solid var(--edge); border-radius: 13px; background: var(--field); }
  .many:focus-within { outline: 2px solid var(--link); }
  .many input { flex: 1; width: auto; min-width: 130px; min-height: 32px; padding: 3px 8px; border: 0; background: none; outline: 0; }
  .chip { display: inline-flex; align-items: center; gap: 2px; min-height: 32px; padding: 2px 4px 2px 12px; border-radius: 99px; background: var(--raise); font-size: 14px; font-weight: 550; overflow-wrap: anywhere; }
  .chip button { display: grid; place-items: center; width: 26px; height: 26px; padding: 0; border: 0; border-radius: 99px; background: none; color: var(--muted); cursor: pointer; }
  .chip button:hover { background: var(--press); color: var(--ink); }
  .list { position: fixed; inset: auto; margin: 0; padding: 6px; border: 0; border-radius: 16px; background: var(--raise); color: var(--ink); overflow-y: auto; overscroll-behavior: contain; box-shadow: 0 18px 44px -12px rgb(0 0 0 / 0.55); }
  .one { display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 9px 12px; border-radius: 11px; font-size: 14.5px; font-weight: 500; cursor: pointer; }
  .one span { overflow-wrap: anywhere; }
  .one small, .list p { color: var(--muted); font-size: 13px; white-space: nowrap; }
  .one:hover, .one[aria-selected="true"] { background: var(--press); }
  .one:hover small, .one[aria-selected="true"] small { color: var(--ink); }
  .list p { padding: 8px 12px; }
</style>
