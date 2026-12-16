<script lang="ts">
  import * as Card from '$lib/components/ui/card';
  import { ClockIcon } from 'phosphor-svelte';
</script>

<section class="placeholder">
  <p class="eyebrow">TIME</p><h1>Time tracking</h1>
  <Card.Root size="sm"><Card.Header><div class="icon"><ClockIcon /></div><Card.Title>Time tracking is next</Card.Title><Card.Description>Timer and time entries are planned for Plan 04.</Card.Description></Card.Header></Card.Root>
</section>
<style>
  .placeholder{display:grid;gap:18px;max-width:620px}.eyebrow{margin:0;color:var(--muted-foreground);font-size:.75rem;letter-spacing:.12em}.placeholder h1{margin:0;font-size:2rem}.icon{display:grid;place-items:center;width:42px;height:42px;margin-bottom:4px;border-radius:var(--radius);background:var(--muted);color:var(--primary)}
</style>
