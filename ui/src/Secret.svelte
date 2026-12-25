<script>
  // For keys of others. Not a password field, so that no browser fills in the login of this
  // page, or offers to keep the key.
  let { value = $bindable(), ...rest } = $props();
  const dots = CSS.supports("-webkit-text-security", "disc");
</script>

<input type={dots ? "text" : "password"} class="secret" autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false" data-1p-ignore data-lpignore="true" data-bwignore bind:value {...rest} />

<style>
  .secret { -webkit-text-security: disc; }
  .secret:placeholder-shown { -webkit-text-security: none; }
</style>
