<script lang="ts">
  type ViewName = 'calendar' | 'stats';
  let current = $state<ViewName>('calendar');
</script>

<section class="view-screen">
  <nav aria-label="View screens"><button class:active={current === 'calendar'} onclick={() => current = 'calendar'}>Calendar</button><button class:active={current === 'stats'} onclick={() => current = 'stats'}>Stats</button></nav>
  <h1>{current === 'calendar' ? 'Calendar' : 'Stats'}</h1>
  <p>{current === 'calendar' ? 'Calendar views are planned for Plan 05.' : 'Stats are planned for Plan 05.'}</p>
</section>

<style>
  .view-screen{display:grid;justify-items:start;gap:20px}.view-screen nav{display:flex;gap:8px;border-bottom:1px solid var(--border);width:100%}.view-screen button{min-height:44px;padding:0 12px;color:var(--text-muted);background:none;border:0;border-bottom:2px solid transparent;font:inherit;cursor:pointer}.view-screen button.active{color:var(--text);border-color:var(--accent)}h1{margin:0;font-size:2rem}p{margin:0;color:var(--text-muted)}
</style>
