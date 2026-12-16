<script lang="ts">
  import { Button } from '$lib/components/ui/button';
  import { Folder, ListChecks } from 'phosphor-svelte';
  import AreaProjectManager from '../projects/AreaProjectManager.svelte';
  import TaskManager from './TaskManager.svelte';

  type Section = 'areas' | 'projects' | 'tasks';
  let section = $state<Section>('areas');
</script>

<section class="act-screen">
  <header class="act-heading">
    <div>
      <p class="eyebrow">Act</p>
      <h1>{section === 'areas' ? 'Areas' : section === 'projects' ? 'Projects' : 'Tasks'}</h1>
    </div>
    <nav class="section-nav" aria-label="Act sections">
      <Button variant={section === 'areas' ? 'secondary' : 'ghost'} onclick={() => section = 'areas'}><Folder size={18} />Areas</Button>
      <Button variant={section === 'projects' ? 'secondary' : 'ghost'} onclick={() => section = 'projects'}><Folder size={18} />Projects</Button>
      <Button variant={section === 'tasks' ? 'secondary' : 'ghost'} onclick={() => section = 'tasks'}><ListChecks size={18} />Tasks</Button>
    </nav>
  </header>

  {#if section === 'areas' || section === 'projects'}
    {#key section}<AreaProjectManager kind={section === 'areas' ? 'area' : 'project'} />{/key}
  {:else}
    <TaskManager />
  {/if}
</section>

<style>
  .act-screen{display:grid;gap:26px}.act-heading{display:flex;align-items:end;justify-content:space-between;gap:24px}.eyebrow{margin:0 0 8px;color:var(--text-muted);font-size:.78rem;letter-spacing:.08em;text-transform:uppercase}h1{font-size:2rem;line-height:1.1;margin:0}.section-nav{display:flex;gap:4px}@media(max-width:620px){.act-heading{align-items:stretch;flex-direction:column;gap:16px}.section-nav{width:100%}.section-nav :global(button){flex:1;min-height:44px;padding-inline:8px;gap:6px}}
</style>
