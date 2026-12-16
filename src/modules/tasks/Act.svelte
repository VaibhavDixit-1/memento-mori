<script lang="ts">
  import { Button } from '$lib/components/ui/button';
  import * as ToggleGroup from '$lib/components/ui/toggle-group';
  import { FolderIcon, ListChecksIcon } from 'phosphor-svelte';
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
    <ToggleGroup.Root type="single" bind:value={section} variant="outline" aria-label="Act sections">
      <ToggleGroup.Item value="areas"><FolderIcon data-icon="inline-start" />Areas</ToggleGroup.Item>
      <ToggleGroup.Item value="projects"><FolderIcon data-icon="inline-start" />Projects</ToggleGroup.Item>
      <ToggleGroup.Item value="tasks"><ListChecksIcon data-icon="inline-start" />Tasks</ToggleGroup.Item>
    </ToggleGroup.Root>
  </header>

  {#if section === 'areas' || section === 'projects'}
    {#key section}<AreaProjectManager kind={section === 'areas' ? 'area' : 'project'} />{/key}
  {:else}
    <TaskManager />
  {/if}
</section>

<style>
  .act-screen{display:grid;gap:26px}.act-heading{display:flex;align-items:end;justify-content:space-between;gap:24px}.eyebrow{margin:0 0 8px;color:var(--text-muted);font-size:.78rem;letter-spacing:.08em;text-transform:uppercase}h1{font-size:2rem;line-height:1.1;margin:0}@media(max-width:620px){.act-heading{align-items:stretch;flex-direction:column;gap:16px}}
</style>
