<script lang="ts">
  import { onMount } from 'svelte';
  import { Button } from '$lib/components/ui/button';
  import { Input } from '$lib/components/ui/input';
  import { Textarea } from '$lib/components/ui/textarea';
  import * as Select from '$lib/components/ui/select';
  import * as ToggleGroup from '$lib/components/ui/toggle-group';
  import * as Tooltip from '$lib/components/ui/tooltip';
  import { BooksIcon, BriefcaseIcon, FolderIcon, HeartIcon, HeartbeatIcon, HouseIcon, PlusIcon, PulseIcon, XIcon, MagnifyingGlassIcon, ArchiveIcon, CheckIcon, FloppyDiskIcon } from 'phosphor-svelte';
  import { storage, type ContainerKind, type RecordDocument, type RecordFields, type RecordSummary } from '$lib/core/storage';

  let { kind }: { kind: ContainerKind } = $props();
  let records = $state<RecordSummary[]>([]);
  let areas = $state<RecordSummary[]>([]);
  let editor = $state<RecordDocument | null>(null);
  let creating = $state(false);
  let includeArchived = $state(false);
  let search = $state('');
  let name = $state('');
  let notes = $state('');
  let areaId = $state('');
  let color = $state('');
  let icon = $state('');
  let busy = $state(false);
  let loading = $state(true);
  let error = $state('');
  let formError = $state('');
  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  let snapshot = '';

  const colors = [
    { label: 'Red', value: '#e56b6f' }, { label: 'Yellow', value: '#e6c45c' },
    { label: 'Green', value: '#71b58b' }, { label: 'Blue', value: '#6e9ee8' },
  ];
  const icons = [
    { name: 'folder', component: FolderIcon }, { name: 'briefcase', component: BriefcaseIcon },
    { name: 'house', component: HouseIcon }, { name: 'heart', component: HeartIcon },
    { name: 'books', component: BooksIcon }, { name: 'heartbeat', component: HeartbeatIcon },
    { name: 'pulse', component: PulseIcon },
  ];
  const isDirty = () => JSON.stringify([name, notes, areaId, color, icon]) !== snapshot;
  const areaName = (id: string | null) => {
    const area = areas.find((item) => item.id === id);
    return area ? `${area.title} · ${area.id.slice(0, 6)}` : 'Area unavailable';
  };

  onMount(() => { void load(); });

  async function load() {
    loading = true;
    error = '';
    try {
      const [rows, areaRows] = await Promise.all([
        storage.listRecords(kind, includeArchived, search),
        kind === 'project' ? storage.listRecords('area', true) : Promise.resolve([]),
      ]);
      records = rows;
      if (kind === 'area') areas = rows;
      else areas = areaRows;
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      loading = false;
    }
  }

  function changeSearch(value: string) {
    search = value;
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => void load(), 220);
  }

  function resetForm() {
    editor = null;
    creating = false;
    name = '';
    notes = '';
    areaId = '';
    color = '';
    icon = '';
    snapshot = '';
    formError = '';
  }

  function requestClose() {
    if (isDirty() && !window.confirm('Discard these changes?')) return;
    resetForm();
  }

  function beginCreate() {
    resetForm();
    creating = true;
    snapshot = JSON.stringify([name, notes, areaId, color, icon]);
  }

  async function beginEdit(item: RecordSummary) {
    busy = true;
    error = '';
    try {
      const loaded = await storage.getRecord(kind, item.id);
      if (!loaded) throw new Error('This record is missing. Refresh the list and try again.');
      editor = loaded;
      creating = false;
      name = String(loaded.fields.name ?? '');
      notes = loaded.body;
      areaId = String(loaded.fields.area ?? '');
      color = String(loaded.fields.color ?? '');
      icon = String(loaded.fields.icon ?? '');
      snapshot = JSON.stringify([name, notes, areaId, color, icon]);
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      busy = false;
    }
  }

  async function reloadEditor() {
    if (!editor) return;
    const id = editor.id;
    formError = '';
    await beginEdit({ id } as RecordSummary);
  }

  function buildFields(): RecordFields {
    const fields: RecordFields = { name: name.trim() };
    if (color) fields.color = color;
    if (icon) fields.icon = icon;
    if (kind === 'project' && areaId) fields.area = areaId;
    return fields;
  }

  function clearFields(): string[] {
    if (!editor) return [];
    return [
      ...(kind === 'project' && !areaId && editor.fields.area ? ['area'] : []),
      ...(!color && editor.fields.color ? ['color'] : []),
      ...(!icon && editor.fields.icon ? ['icon'] : []),
    ];
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!name.trim()) { formError = `Enter a ${kind} name.`; return; }
    busy = true;
    formError = '';
    try {
      if (creating) await storage.createRecord(kind, buildFields(), notes);
      else if (editor) await storage.updateRecord(kind, editor.id, buildFields(), notes, editor.revision, clearFields());
      resetForm();
      await load();
    } catch (cause) {
      formError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      busy = false;
    }
  }

  async function toggleArchive() {
    if (!editor) return;
    busy = true;
    formError = '';
    try {
      await storage.setArchived(kind, editor.id, editor.fields.status !== 'archived', editor.revision);
      resetForm();
      await load();
    } catch (cause) {
      formError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      busy = false;
    }
  }
</script>

{#if editor || creating}
  <section class="editor" aria-labelledby="editor-title">
    <div class="editor-heading"><div><p class="eyebrow">{creating ? 'New' : 'Edit'}</p><h2 id="editor-title">{creating ? `Create ${kind}` : name}</h2></div><Button variant="ghost" onclick={requestClose}>Cancel</Button></div>
    <form onsubmit={save}>
      <label class="field"><span>Name</span><Input bind:value={name} maxlength={160} autocomplete="off" required /></label>
      {#if kind === 'project'}
        <label class="field"><span>Area</span><Select.Root type="single" bind:value={areaId}><Select.Trigger class="w-full"><Select.Value placeholder="No Area" /></Select.Trigger><Select.Content>{#each areas.filter((item) => !item.archived || item.id === editor?.fields.area) as area (area.id)}<Select.Item value={area.id} label={`${area.title} · ${area.id.slice(0, 6)}`}>{area.title} · {area.id.slice(0, 6)}{area.archived ? ' (archived)' : ''}</Select.Item>{/each}</Select.Content></Select.Root></label>
      {/if}
      <label class="field"><span>Notes</span><Textarea bind:value={notes} rows={7} placeholder="Markdown notes" /></label>
      <fieldset class="choices"><legend>Color</legend><div class="swatches"><ToggleGroup.Root type="single" bind:value={color} variant="outline" size="sm" aria-label="Record color">{#each colors as option (option.value)}<ToggleGroup.Item value={option.value} aria-label={option.label} title={option.label}><span style:--swatch={option.value}></span></ToggleGroup.Item>{/each}</ToggleGroup.Root><Tooltip.Root><Tooltip.Trigger><Button type="button" size="icon-sm" variant="ghost" aria-label="Clear color" onclick={() => color = ''}><XIcon /></Button></Tooltip.Trigger><Tooltip.Content>No color</Tooltip.Content></Tooltip.Root></div></fieldset>
      <fieldset class="choices"><legend>Icon</legend><div class="icon-picker"><ToggleGroup.Root type="single" bind:value={icon} variant="outline" size="sm" aria-label="Area or project icon">{#each icons as option (option.name)}{@const Icon=option.component}<ToggleGroup.Item value={option.name} aria-label={option.name} title={option.name}><Icon /></ToggleGroup.Item>{/each}</ToggleGroup.Root><Tooltip.Root><Tooltip.Trigger><Button type="button" size="icon-sm" variant="ghost" aria-label="Clear icon" onclick={() => icon = ''}><XIcon /></Button></Tooltip.Trigger><Tooltip.Content>No icon</Tooltip.Content></Tooltip.Root></div></fieldset>
      {#if formError}<div class="form-error"><p class="error" role="alert">{formError}</p>{#if editor && formError.includes('changed while it was open')}<Button type="button" variant="outline" onclick={reloadEditor}>Reload record</Button>{/if}</div>{/if}
      <div class="actions">
        <Button type="submit" disabled={busy}><FloppyDiskIcon data-icon="inline-start" />{busy ? 'Saving…' : creating ? `Create ${kind}` : 'Save changes'}</Button>
        {#if editor}<Button type="button" variant="outline" disabled={busy} onclick={toggleArchive}><ArchiveIcon data-icon="inline-start" />{editor.fields.status === 'archived' ? 'Unarchive' : 'Archive'}</Button>{/if}
      </div>
    </form>
  </section>
{:else}
  <section class="manager" aria-label={`${kind} list`}>
    <div class="toolbar">
      <div class="search-box"><MagnifyingGlassIcon /><Input aria-label={`Search ${kind}s`} placeholder={`Search ${kind}s`} value={search} oninput={(event) => changeSearch(event.currentTarget.value)} /></div>
      <label class="archive-filter"><input type="checkbox" bind:checked={includeArchived} onchange={() => void load()} />Archived</label>
      <Tooltip.Root><Tooltip.Trigger><Button size="icon" aria-label={`Create ${kind}`} onclick={beginCreate}><PlusIcon /></Button></Tooltip.Trigger><Tooltip.Content>Create {kind}</Tooltip.Content></Tooltip.Root>
    </div>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if loading}<p class="state">Loading {kind}s…</p>
    {:else if records.length === 0}
      <div class="empty"><h2>{search ? 'No matches' : `No ${kind}s yet`}</h2><p>{search ? 'Try a shorter name.' : `Create a ${kind} to organize related work.`}</p>{#if !search}<Button onclick={beginCreate}>Create {kind}</Button>{/if}</div>
    {:else}
      <ul class="record-list">
        {#each records as item (item.id)}
          <li><button class="record" type="button" onclick={() => void beginEdit(item)} disabled={busy}>
            <span class="record-main"><span class="record-title"><span class="color-mark" style:--record-color={item.color ?? 'transparent'}></span>{#each icons.filter((option) => option.name === item.icon) as option (option.name)}{@const RecordIcon=option.component}<RecordIcon class="record-icon" />{/each}{item.title}</span>{#if kind === 'project' && item.areaId}<span class="context">ID · {item.id.slice(0, 6)} · {areaName(item.areaId)}</span>{:else}<span class="context">ID · {item.id.slice(0, 6)}</span>{/if}</span>
            <span class="record-meta">{item.archived ? 'Archived' : item.created ? new Date(item.created).toLocaleDateString() : ''}</span>
          </button></li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

<style>
  .manager,.editor{display:grid;gap:18px}.toolbar{display:flex;align-items:center;gap:10px}.toolbar :global(input:not([type=checkbox])){max-width:360px}.archive-filter{display:flex;align-items:center;gap:8px;white-space:nowrap;color:var(--text-muted);font-size:.9rem;min-height:44px}.archive-filter input{width:18px;height:18px;accent-color:var(--accent)}.record-list{list-style:none;margin:0;padding:0;border-top:1px solid var(--border)}.record-list li{border-bottom:1px solid var(--border)}.record{border:0;background:none;color:inherit;width:100%;min-height:66px;padding:12px 10px;display:flex;align-items:center;justify-content:space-between;text-align:left;gap:20px;cursor:pointer}.record:hover{background:color-mix(in srgb,var(--surface),var(--text) 5%)}.record:focus-visible{outline:2px solid var(--accent);outline-offset:2px}.record-title{display:flex;align-items:center;gap:8px;font-weight:600}.record-title :global(svg){color:var(--text-muted)}.color-mark{width:10px;height:10px;border-radius:50%;background:var(--record-color);flex:none}.record-main{display:grid;gap:4px;min-width:0}.context,.record-meta,.state{font-size:.86rem;color:var(--text-muted)}.record-meta{white-space:nowrap}.empty{padding:38px 12px;border-top:1px solid var(--border)}.empty h2{font-size:1.1rem;margin:0 0 6px}.empty p{margin:0 0 18px;color:var(--text-muted)}.editor{border-top:1px solid var(--border);padding-top:24px;max-width:620px}.editor-heading{display:flex;justify-content:space-between;align-items:start;gap:12px}.editor h2{font-size:1.35rem;margin:0}.eyebrow{margin:0 0 6px;color:var(--text-muted);font-size:.78rem;letter-spacing:.08em;text-transform:uppercase}form{display:grid;gap:16px}.field{display:grid;gap:7px;font-size:.9rem;font-weight:550}.choices{border:0;padding:0;margin:0}.choices legend{font-size:.9rem;font-weight:550;margin-bottom:8px}.swatches,.icon-picker{display:flex;gap:10px;flex-wrap:wrap;align-items:center}.swatches :global([data-slot=toggle-group-item]),.icon-picker :global([data-slot=toggle-group-item]){min-width:42px;min-height:42px}.swatches :global(span[style]),.swatches span{display:block;width:22px;height:22px;border-radius:999px;background:var(--swatch)}.actions,.form-error{display:flex;gap:10px;flex-wrap:wrap;align-items:center}.actions :global(button),.toolbar :global(button),.editor-heading :global(button),.form-error :global(button){min-height:44px}.error{color:var(--accent-secondary);margin:0}.state{margin:16px 0}@media(max-width:560px){.toolbar{display:grid;grid-template-columns:1fr auto;gap:8px}.toolbar :global(input:not([type=checkbox])){max-width:none;grid-column:1/-1}.record{min-height:64px;padding-inline:4px}.record-meta{font-size:.78rem}}
</style>
