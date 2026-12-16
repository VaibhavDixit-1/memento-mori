<script lang="ts">
  import * as ToggleGroup from '$lib/components/ui/toggle-group';
  import { CalendarBlankIcon, ChartLineIcon } from 'phosphor-svelte';
  type ViewName = 'calendar' | 'stats';
  let current = $state<ViewName>('calendar');
</script>

<section class="view-screen">
  <ToggleGroup.Root type="single" bind:value={current} variant="outline" aria-label="View screens"><ToggleGroup.Item value="calendar"><CalendarBlankIcon data-icon="inline-start" />Calendar</ToggleGroup.Item><ToggleGroup.Item value="stats"><ChartLineIcon data-icon="inline-start" />Stats</ToggleGroup.Item></ToggleGroup.Root>
  <h1>{current === 'calendar' ? 'Calendar' : 'Stats'}</h1>
  <p>{current === 'calendar' ? 'Calendar views are planned for Plan 05.' : 'Stats are planned for Plan 05.'}</p>
</section>

<style>
  .view-screen{display:grid;justify-items:start;gap:20px}h1{margin:0;font-size:2rem}p{margin:0;color:var(--text-muted)}
</style>
