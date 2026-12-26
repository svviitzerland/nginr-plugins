<script>
  // Under a list that is too long to show whole.
  let { count, all = $bindable(false) } = $props();
</script>

<div><button class="btn plain small" type="button" aria-expanded={all} onclick={() => (all = !all)}>{all ? "Show fewer" : `Show all ${count}`}</button></div>

<style>
  div { padding: 8px 24px 12px; }
  @media (max-width: 760px) { div { padding-inline: 18px; } }
</style>
