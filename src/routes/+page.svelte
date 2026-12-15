<script lang="ts">
  import { appModules, appContext } from '$lib/core/modules';
  import { onMount } from 'svelte';
  import { storage } from '$lib/core/storage';
  import { Button } from '$lib/components/ui/button';
  import { House, ListChecks, Clock, Folder, CalendarBlank, Wrench } from 'phosphor-svelte';
  let activeId = $state(appModules[0]?.id ?? 'diagnostics');
  let active = $derived(appModules.find(item => item.id === activeId) ?? appModules[0]);
  onMount(() => { for(const item of appModules) void item.onLoad?.(appContext); const rescan=()=>{if(document.visibilityState==='visible') void Promise.all([storage.listTree(), storage.indexSummary()]).catch(()=>undefined)}; document.addEventListener('visibilitychange',rescan); return ()=>document.removeEventListener('visibilitychange',rescan); });
  const icons = { diagnostics: Wrench, tasks: ListChecks, time: Clock, projects: Folder, calendar: CalendarBlank };
</script>
<svelte:head><title>Memento Mori</title><meta name="theme-color" content="#000000" /></svelte:head>
<div class="app-shell">
  <aside class="sidebar"><div class="brand"><div class="mark"><House size={20} weight="duotone" /></div><span>Memento Mori</span></div><p class="nav-label">Workspace</p><nav>{#each appModules as item (item.id)}{@const Icon=icons[item.id as keyof typeof icons] ?? House}{@const isActive=activeId===item.id}<Button variant={isActive?'secondary':'ghost'} size="sm" class="w-full justify-start" aria-current={isActive?'page':undefined} onclick={()=>activeId=item.id}><Icon size={20} weight={isActive?'fill':'regular'} data-icon="inline-start" /><span>{item.title}</span></Button>{/each}</nav></aside>
  <main><header class="mobile-head"><span class="mark"><House size={19} weight="duotone" /></span><span>{active?.title ?? 'Memento Mori'}</span></header><div class="content">{#if active}<active.component />{/if}</div></main>
  <nav class="bottom-nav" aria-label="Main navigation">{#each appModules as item (item.id)}{@const Icon=icons[item.id as keyof typeof icons] ?? House}{@const isActive=activeId===item.id}<Button variant={isActive?'secondary':'ghost'} size="xs" class="min-w-0 min-h-12 flex-1 flex-col gap-0.5 whitespace-nowrap px-1 text-[0.65rem]" aria-current={isActive?'page':undefined} onclick={()=>activeId=item.id}><Icon size={22} weight={isActive?'fill':'regular'} /><span>{item.title}</span></Button>{/each}</nav>
</div>
<style>
.app-shell{min-height:100dvh;display:grid;grid-template-columns:230px minmax(0,1fr);background:var(--bg);color:var(--text)}.sidebar{height:100dvh;position:sticky;top:0;background:var(--surface);padding:24px 14px;display:flex;flex-direction:column}.brand{display:flex;align-items:center;gap:10px;font-weight:700;padding:0 10px 34px}.mark{width:34px;height:34px;display:grid;place-items:center;color:var(--accent)}.nav-label{font-size:.8rem;color:var(--text-muted);padding-left:14px;margin-bottom:8px}.sidebar nav{display:grid;gap:5px}main{min-width:0}.content{max-width:1120px;margin:auto;padding:36px 40px 50px}.mobile-head,.bottom-nav{display:none}@media(max-width:720px){.app-shell{display:block;padding-bottom:calc(66px + env(safe-area-inset-bottom))}.sidebar{display:none}.content{padding:22px 16px calc(20px + env(safe-area-inset-bottom))}.mobile-head{height:56px;display:flex;align-items:center;gap:10px;padding:env(safe-area-inset-top) 16px 0;background:var(--surface);font-weight:650}.mark{width:30px;height:30px}.bottom-nav{display:flex;position:fixed;z-index:5;bottom:0;left:0;right:0;padding:6px 4px calc(6px + env(safe-area-inset-bottom));background:#080808;justify-content:space-around}}
</style>
