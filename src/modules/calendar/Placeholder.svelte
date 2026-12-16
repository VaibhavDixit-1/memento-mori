<script lang="ts">
  import * as Card from '$lib/components/ui/card';
  import { CalendarBlankIcon, ChartLineIcon } from 'phosphor-svelte';
</script>

<section class="placeholder">
  <p class="eyebrow">VIEW</p><h1>Calendar &amp; stats</h1>
  <div class="destinations">
    <Card.Root size="sm"><Card.Header><CalendarBlankIcon class="icon" /><Card.Title>Calendar</Card.Title><Card.Description>Calendar views are planned for Plan 05.</Card.Description></Card.Header></Card.Root>
    <Card.Root size="sm"><Card.Header><ChartLineIcon class="icon" /><Card.Title>Stats</Card.Title><Card.Description>Activity summaries are planned for Plan 05.</Card.Description></Card.Header></Card.Root>
  </div>
</section>
<style>
  .placeholder{display:grid;gap:18px}.eyebrow{margin:0;color:var(--muted-foreground);font-size:.75rem;letter-spacing:.12em}.placeholder h1{margin:0;font-size:2rem}.destinations{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px}.destinations :global(svg){width:22px;color:var(--primary)}@media(max-width:600px){.destinations{grid-template-columns:1fr}}
</style>
