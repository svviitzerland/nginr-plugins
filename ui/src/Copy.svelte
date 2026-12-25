<script>
  let { text } = $props();
  let done = $state(false);
  async function copy(e) {
    try {
      await navigator.clipboard.writeText(text);
      done = true;
      setTimeout(() => (done = false), 1600);
    } catch {
      // no clipboard without https: mark it, so that a key press copies it
      getSelection().selectAllChildren(e.target.parentElement.querySelector("code"));
    }
  }
</script>

<div class="code">
  <code>{text}</code>
  <button class="btn plain small" type="button" onclick={copy} aria-live="polite">{done ? "Copied" : "Copy"}</button>
</div>
