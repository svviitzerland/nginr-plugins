<script>
  import More from "./More.svelte";
  import { num } from "./lib.svelte.js";
  let { apps, dead, bare } = $props();
  const SHORT = 8;
  let all = $state(false);
  const share = (n) => `${num(n * 100)}%`;
  const known = (n) => typeof n === "number";
  const rank = (u) => (dead(u) ? 0 : u.errors >= 0.01 || u.cpu >= 0.9 || u.memory >= 0.9 ? 1 : 2);
  // by address within a rank, so rows do not jump with every new number
  let rows = $derived(apps.map((u) => ({ u, rank: rank(u) })).sort((a, b) => a.rank - b.rank || a.u.address.localeCompare(b.u.address, "en", { numeric: true })));
  // an older nginr knows less, and only some machines tell how busy they are
  let has = $derived(Object.fromEntries(["errors", "cpu", "memory"].map((k) => [k, apps.some((u) => known(u[k]))])));
  const took = (u) => u.answer_ms ?? (u.last_latency_ms || null);
</script>

<section class="part">
  <div class="head"><h2>Your apps</h2></div>
  <div class="card list">
    <table>
      <thead><tr><th>App</th><th>State</th><th>Open now</th><th>Answers in</th>{#if has.errors}<th>Errors</th>{/if}{#if has.cpu}<th>CPU</th>{/if}{#if has.memory}<th>Memory</th>{/if}</tr></thead>
      <tbody>
        {#each all ? rows : rows.slice(0, SHORT) as { u, rank } (u.address)}
          <tr>
            <td>{bare(u.address)}</td>
            <td>{#if rank === 0}<span class="tag bad">Not answering</span>{:else if u.total_requests}<span class="tag good">Working</span>{:else}<span class="tag">Not used yet</span>{/if}</td>
            <td class="num" data-name="Open">{num(u.num_requests)}</td>
            <td class="num" data-name="Answers in">{known(took(u)) ? `${num(took(u))} ms` : ""}</td>
            {#if has.errors}<td class={["num", u.errors >= 0.01 && "bad"]} data-name="Errors">{known(u.errors) ? share(u.errors) : ""}</td>{/if}
            {#if has.cpu}<td class={["num", u.cpu >= 0.9 && "bad"]} data-name="CPU">{known(u.cpu) ? share(Math.round(u.cpu * 100) / 100) : ""}</td>{/if}
            {#if has.memory}<td class={["num", u.memory >= 0.9 && "bad"]} data-name="Memory">{known(u.memory) ? share(Math.round(u.memory * 100) / 100) : ""}</td>{/if}
          </tr>
        {/each}
      </tbody>
    </table>
    {#if rows.length > SHORT}<More count={rows.length} bind:all />{/if}
  </div>
</section>

<style>
  th:nth-child(2), td:nth-child(2) { text-align: left; }
  td:nth-child(2) { width: 22%; }
  @media (max-width: 760px) { td:nth-child(2) { width: auto; } }
</style>
