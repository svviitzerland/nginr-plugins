<script module>
  // what had the focus before the first window, one window can follow another
  let from = null;
</script>

<script>
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  // A window with a form. `run` saves and `remove` takes away, both then close it.
  let { title, save = "Save", saving = "Saving", run, remove = null, close, children } = $props();
  let box;
  let busy = $state("");
  let error = $state("");
  let sure = $state(false);
  onMount(() => {
    if (!document.activeElement?.closest("dialog")) from = document.activeElement;
    box.showModal();
    (box.querySelector(".body :is(input, button, select)") ?? box.querySelector("footer .btn:last-child")).focus();
    return () => setTimeout(() => {
      if (document.querySelector("dialog[open]")) return;
      // a row that was removed took its button along
      const to = from?.isConnected && from !== document.body ? from : document.querySelector("main");
      to?.focus({ preventScroll: true });
    });
  });

  async function go(what, f) {
    [busy, error] = [what, ""];
    try {
      if ((await f()) !== false) close();
    } catch (e) {
      error = e.message;
    }
    [busy, sure] = ["", false];
  }
</script>

<dialog bind:this={box} aria-labelledby="title" oncancel={(e) => (e.preventDefault(), run && !busy && close())}>
  <form method="dialog" autocomplete="off" onsubmit={(e) => (e.preventDefault(), run ? go("save", run) : close())}>
    <header><h2 id="title">{title}</h2>{#if run}<button class="icon" type="button" aria-label="Close" disabled={!!busy} onclick={close}><Icon name="close" /></button>{/if}</header>
    <div class="body">
      {@render children()}
      {#if error}<p class="err" role="alert">{error}</p>{/if}
    </div>
    <footer>
      {#if remove}
        <div class="away">
          {#if sure}
            <button class="btn danger" type="button" disabled={!!busy} onclick={() => go("remove", remove)}>Yes, remove it</button>
          {:else}
            <button class="btn bare" type="button" disabled={!!busy} onclick={() => (sure = true)}>Remove</button>
          {/if}
        </div>
      {/if}
      {#if run}<button class="btn plain" type="button" disabled={!!busy} onclick={close}>Cancel</button>{/if}
      <button class="btn" disabled={!!busy}>{busy === "save" ? saving : save}</button>
    </footer>
  </form>
</dialog>

<style>
  dialog { width: min(600px, 100vw - 32px); max-width: none; max-height: min(780px, 100dvh - 48px); padding: 0; border: 0; border-radius: 26px; background: var(--panel); color: var(--ink); overflow: hidden; box-shadow: 0 30px 80px -20px rgb(0 0 0 / 0.5); }
  dialog[open] { display: grid; animation: in 0.2s cubic-bezier(0.16, 1, 0.3, 1); }
  dialog::backdrop { background: rgb(15 10 7 / 0.6); }
  @keyframes in { from { opacity: 0; transform: translateY(14px); } }
  form { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; min-height: 0; max-height: inherit; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 72px; padding: 16px 16px 8px 26px; }
  h2 { font-size: 21px; overflow-wrap: anywhere; }
  .body { display: grid; align-content: start; gap: 20px; padding: 8px 26px 18px; overflow-y: auto; overscroll-behavior: contain; }
  footer { display: flex; justify-content: flex-end; gap: 8px; padding: 14px 26px 22px; }
  .away { margin-right: auto; }
  .bare { background: none; color: var(--bad); padding-inline: 14px; margin-left: -14px; }
  .bare:hover { background: var(--bad-bg); }
  @media (max-width: 620px) {
    dialog { width: 100vw; max-height: calc(100dvh - 28px); margin: auto 0 0; border-radius: 26px 26px 0 0; }
    header { padding-left: 20px; }
    .body { padding-inline: 20px; }
    footer { padding: 12px 20px max(18px, env(safe-area-inset-bottom)); }
  }
</style>
