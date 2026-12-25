<script>
  // Asks once more right where the button was, so nothing covers what it is about.
  let { what, label = "Remove", sure = "Remove", run } = $props();
  let asked = $state(false);
  let busy = $state(false);
  async function go() {
    busy = true;
    await run();
    busy = asked = false;
  }
</script>

{#if asked}
  <button class="btn danger small" type="button" disabled={busy} onclick={go}>{sure} {what}?</button>
  <button class="btn plain small" type="button" onclick={() => (asked = false)}>Keep</button>
{:else}
  <button class="btn plain small" type="button" onclick={() => (asked = true)} aria-label="{label} {what}">{label}</button>
{/if}
