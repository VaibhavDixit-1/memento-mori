<script lang="ts">
  import { onMount } from 'svelte';
  import { Button } from '$lib/components/ui/button';
  import { Input } from '$lib/components/ui/input';
  import { storage, type ChildTaskAction, type RecordDocument, type RecordFields, type RecordSummary, type TaskCollection, type TaskSummary } from '$lib/core/storage';

  const collections: { id: TaskCollection; label: string }[] = [
    { id: 'inbox', label: 'Inbox' }, { id: 'active', label: 'All active' }, { id: 'flagged', label: 'Flagged' },
    { id: 'completed', label: 'Completed' }, { id: 'trash', label: 'Trash' },
  ];
  let collection = $state<TaskCollection>('inbox');
  let tasks = $state<TaskSummary[]>([]);
  let areas = $state<RecordSummary[]>([]);
  let projects = $state<RecordSummary[]>([]);
  let areaId = $state('');
  let projectId = $state('');
  let search = $state('');
  let editor = $state<RecordDocument | null>(null);
  let creating = $state(false);
  let title = $state('');
  let body = $state('');
  let directArea = $state('');
  let directProject = $state('');
  let parentId = $state('');
  let flagColor = $state<'red' | 'yellow' | 'green' | 'blue' | ''>('');
  let busy = $state(false);
  let loading = $state(true);
  let error = $state('');
  let formError = $state('');
  let snapshot = '';
  let transitionTarget = $state<TaskSummary | null>(null);
  let transitionStatus = $state<'done' | 'wont'>('done');
  let loadToken = 0;
  let trashTarget = $state<TaskSummary | null>(null);
  let orderedTasks = $derived.by(() => {
    const byParent = new Map<string | null, TaskSummary[]>();
    for (const row of tasks) {
      const parent = row.parentId && tasks.some((candidate) => candidate.id === row.parentId) ? row.parentId : null;
      const group = byParent.get(parent) ?? []; group.push(row); byParent.set(parent, group);
    }
    const ordered: TaskSummary[] = []; const visited = new Set<string>();
    const walk = (parent: string | null) => { for (const row of byParent.get(parent) ?? []) { if (visited.has(row.id)) continue; visited.add(row.id); ordered.push(row); walk(row.id); } };
    walk(null); for (const row of tasks) if (!visited.has(row.id)) ordered.push(row);
    return ordered;
  });

  onMount(() => { void load(); });
  $effect(() => { collection; areaId; projectId; search; void load(); });

  async function load() {
    const token = ++loadToken;
    loading = true;
    error = '';
    try {
      const [areaRows, projectRows] = await Promise.all([storage.listRecords('area', true), storage.listRecords('project', true)]);
      if (token !== loadToken) return;
      areas = areaRows;
      projects = projectRows;
      if ((collection === 'area' && !areaId) || (collection === 'project' && !projectId)) { tasks = []; return; }
      const rows = await storage.listTasks(collection, search, collection === 'area' ? areaId : null, collection === 'project' ? projectId : null);
      if (token === loadToken) tasks = rows;
    } catch (cause) {
      if (token === loadToken) error = cause instanceof Error ? cause.message : String(cause);
    } finally { if (token === loadToken) loading = false; }
  }

  function reset() {
    editor = null; creating = false; title = ''; body = ''; directArea = ''; directProject = ''; parentId = ''; flagColor = ''; snapshot = ''; formError = '';
  }
  function dirty() { return JSON.stringify([title, body, directArea, directProject, parentId, flagColor]) !== snapshot; }
  function closeEditor() { if (dirty() && !window.confirm('Discard these task changes?')) return; reset(); }
  function beginCreate(parent: string | null = null) {
    reset(); creating = true; parentId = parent ?? '';
    if (!parent && collection === 'area') directArea = areaId;
    if (!parent && collection === 'project') directProject = projectId;
    snapshot = JSON.stringify([title, body, directArea, directProject, parentId, flagColor]);
  }
  async function beginEdit(row: TaskSummary) {
    busy = true; error = '';
    try {
      const doc = await storage.getRecord('task', row.id);
      if (!doc) throw new Error('This task is missing. Refresh the list and try again.');
      editor = doc; creating = false; title = String(doc.fields.title ?? ''); body = doc.body;
      directArea = String(doc.fields.area ?? ''); directProject = String(doc.fields.project ?? ''); parentId = String(doc.fields.parent ?? ''); flagColor = String(doc.fields.flag ?? '') as typeof flagColor;
      snapshot = JSON.stringify([title, body, directArea, directProject, parentId, flagColor]);
    } catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  function fields(): RecordFields {
    const result: RecordFields = { title: title.trim() };
    if (flagColor) result.flag = flagColor;
    if (directArea) result.area = directArea;
    if (directProject) result.project = directProject;
    if (parentId) result.parent = parentId;
    return result;
  }
  function clearFields(): string[] {
    if (!editor) return [];
    return [
      ...(!directArea && editor.fields.area ? ['area'] : []),
      ...(!directProject && editor.fields.project ? ['project'] : []),
      ...(!parentId && editor.fields.parent ? ['parent'] : []),
      ...(!flagColor && editor.fields.flag ? ['flag'] : []),
    ];
  }
  async function allTaskRows(): Promise<TaskSummary[]> {
    const [active, completed, trashed] = await Promise.all([storage.listTasks('active'), storage.listTasks('completed'), storage.listTasks('trash')]);
    return [...active, ...completed, ...trashed];
  }
  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!title.trim()) { formError = 'Enter a task title.'; return; }
    busy = true; formError = '';
    try {
      if (creating) await storage.createRecord('task', fields(), body);
      else if (editor) await storage.updateRecord('task', editor.id, fields(), body, editor.revision, clearFields());
      reset(); await load();
    } catch (cause) { formError = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  async function reloadEditor() { if (editor) await beginEdit({ id: editor.id } as TaskSummary); }
  async function toggleFlag(row: TaskSummary) {
    busy = true; error = '';
    try { const doc = await storage.getRecord('task', row.id); if (!doc) throw new Error('Task is missing'); await storage.setTaskFlag(row.id, row.flagColor ? null : 'red', doc.revision); await load(); }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  async function setStatus(row: TaskSummary, status: 'open' | 'done' | 'wont') {
    if (row.status === status) return;
    const doc = await storage.getRecord('task', row.id); if (!doc) { error = 'Task is missing'; return; }
    busy = true; error = '';
    try {
      if (status !== 'open' && row.kind === 'task') {
        const allTasks = await allTaskRows();
        if (hasOpenDescendant(row.id, allTasks)) { transitionTarget = row; transitionStatus = status; trashTarget = null; return; }
      }
      await storage.transitionTask(row.id, status, doc.revision); await load();
    }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  async function finishTransition(action: ChildTaskAction) {
    const row = transitionTarget; if (!row) return; transitionTarget = null;
    if (action === 'cancel') return;
    busy = true; error = '';
    try { const doc = await storage.getRecord('task', row.id); if (!doc) throw new Error('Task is missing'); await storage.transitionTask(row.id, transitionStatus, doc.revision, action); await load(); }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  async function trash(row: TaskSummary) {
    busy = true; error = '';
    try {
      const allTasks = await allTaskRows();
      const hasChildren = allTasks.some((item) => item.parentId === row.id);
      if (hasChildren) { trashTarget = row; transitionTarget = null; return; }
      const doc = await storage.getRecord('task', row.id); if (!doc) throw new Error('Task is missing');
      await storage.trashTask(row.id, doc.revision); await load();
    }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  async function finishTrash(action: ChildTaskAction) {
    const row = trashTarget; if (!row) return; trashTarget = null;
    if (action === 'cancel') return;
    busy = true; error = '';
    try { const doc = await storage.getRecord('task', row.id); if (!doc) throw new Error('Task is missing'); await storage.trashTask(row.id, doc.revision, action); await load(); }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  async function restore(row: TaskSummary) {
    const doc = await storage.getRecord('task', row.id); if (!doc) { error = 'Task is missing'; return; }
    busy = true; error = '';
    try { await storage.restoreTask(row.id, doc.revision); await load(); }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  async function permanentlyDelete(row: TaskSummary) {
    if (!window.confirm(`Permanently delete “${row.title}”? This cannot be undone.`)) return;
    busy = true; error = '';
    try { await storage.permanentlyDeleteTask(row.id, true); await load(); }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  async function promote(row: TaskSummary) {
    if (!window.confirm(`Turn “${row.title}” into a Project? Its direct subtasks will move into that Project.`)) return;
    const doc = await storage.getRecord('task', row.id); if (!doc) { error = 'Task is missing'; return; }
    busy = true; error = '';
    try { await storage.promoteTask(row.id, doc.revision); await load(); }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
  function depth(row: TaskSummary): number {
    let count = 0; let parent = row.parentId; const visited = new Set<string>();
    while (parent && !visited.has(parent)) { visited.add(parent); const visibleParent = tasks.find((item) => item.id === parent); if (!visibleParent) break; count++; parent = visibleParent.parentId; }
    return Math.min(count, 5);
  }
  function hasOpenDescendant(id: string, rows: TaskSummary[]): boolean {
    const byId = new Map(rows.map((row) => [row.id, row]));
    return rows.some((row) => {
      if (row.status !== 'open') return false;
      let parent = row.parentId; const visited = new Set<string>();
      while (parent && !visited.has(parent)) { if (parent === id) return true; visited.add(parent); parent = byId.get(parent)?.parentId ?? null; }
      return false;
    });
  }
  function context(row: TaskSummary): string {
    const areaRow = row.areaId ? areas.find((item) => item.id === row.areaId) : undefined;
    const projectRow = row.projectId ? projects.find((item) => item.id === row.projectId) : undefined;
    const area = row.areaId ? areaRow ? `${areaRow.title} · ${row.areaId.slice(0,6)}` : `Area unavailable · ${row.areaId.slice(0,6)}` : '';
    const project = row.projectId ? projectRow ? `${projectRow.title} · ${row.projectId.slice(0,6)}` : `Project unavailable · ${row.projectId.slice(0,6)}` : '';
    return [area, project].filter(Boolean).join(' / ');
  }
</script>

<section class="tasks-screen">
  {#if editor || creating}
    <form class="editor" onsubmit={save}>
      <header><div><p class="eyebrow">{creating ? 'New task' : 'Task'}</p><h2>{creating ? 'Create task' : title}</h2></div><Button type="button" variant="ghost" onclick={closeEditor}>Close</Button></header>
      <label>Title <Input bind:value={title} maxlength={240} required /></label>
      <label>Notes <textarea bind:value={body} rows="8" placeholder="Markdown notes"></textarea></label>
      <div class="selectors">
        <label>Area<select bind:value={directArea} onchange={() => { if (directArea) directProject = ''; }}><option value="">Inherit or none</option>{#each areas.filter((item) => !item.archived || item.id === directArea) as area}<option value={area.id}>{area.title}{area.archived ? ' · archived' : ''} · {area.id.slice(0,6)}</option>{/each}</select></label>
        <label>Project<select bind:value={directProject} onchange={() => { if (directProject) directArea = ''; }}><option value="">Inherit or none</option>{#each projects.filter((item) => !item.archived || item.id === directProject) as project}<option value={project.id}>{project.title}{project.archived ? ' · archived' : ''} · {project.id.slice(0,6)}</option>{/each}</select></label>
        <label>Parent task<select bind:value={parentId}><option value="">No parent</option>{#if parentId && !tasks.some((row) => row.id === parentId)}<option value={parentId}>Linked task · {parentId}</option>{/if}{#each tasks.filter((row) => row.kind === 'task' && row.id !== editor?.id) as row}<option value={row.id}>{row.title} · {row.id.slice(0,6)}</option>{/each}</select></label>
      </div>
      <fieldset class="flag-picker"><legend>Flag</legend>{#each ['red','yellow','green','blue'] as shade}<button type="button" class:chosen={flagColor === shade} aria-label={`${shade} flag`} aria-pressed={flagColor === shade} onclick={() => flagColor = flagColor === shade ? '' : shade as typeof flagColor}><span class={`flag-dot ${shade}`}></span></button>{/each}</fieldset>
      {#if formError}<p class="error" role="alert">{formError}</p>{#if editor}<Button type="button" variant="outline" onclick={reloadEditor}>Reload latest file</Button>{/if}{/if}
      <div class="actions"><Button type="submit" disabled={busy}>{busy ? 'Saving…' : 'Save task'}</Button><Button type="button" variant="ghost" onclick={closeEditor}>Cancel</Button></div>
    </form>
  {:else}
    <nav class="collections" aria-label="Task collections">{#each collections as item}<Button size="sm" variant={collection === item.id ? 'secondary' : 'ghost'} onclick={() => collection = item.id}>{item.label}</Button>{/each}<Button size="sm" variant={collection === 'area' ? 'secondary' : 'ghost'} onclick={() => collection = 'area'}>Area</Button><Button size="sm" variant={collection === 'project' ? 'secondary' : 'ghost'} onclick={() => collection = 'project'}>Project</Button></nav>
    {#if collection === 'area'}<label class="filter">Area<select bind:value={areaId}><option value="">Choose an Area</option>{#each areas as area}<option value={area.id}>{area.title} · {area.id.slice(0,6)}{area.archived ? ' (archived)' : ''}</option>{/each}</select></label>{/if}
    {#if collection === 'project'}<label class="filter">Project<select bind:value={projectId}><option value="">Choose a Project</option>{#each projects as project}<option value={project.id}>{project.title} · {project.id.slice(0,6)}{project.archived ? ' (archived)' : ''}</option>{/each}</select></label>{/if}
    <div class="toolbar"><Input aria-label="Search task titles" placeholder="Search task titles" bind:value={search} /><Button onclick={() => beginCreate()}>New task</Button></div>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if loading}<p class="muted">Loading tasks…</p>
    {:else if tasks.length === 0}<p class="muted">No tasks in this collection.</p>
    {:else}<ul class="task-list">{#each orderedTasks as row (row.id)}<li style={`--depth:${depth(row)}`}>
      <div class="task-copy"><button class="task-title" onclick={() => void beginEdit(row)}>{row.title}</button><small>{context(row)}{context(row) ? ' · ' : ''}{row.status}</small></div>
      <div class="row-actions">
        {#if row.kind === 'trashed_task'}<Button size="sm" variant="ghost" disabled={busy} onclick={() => void restore(row)}>Restore</Button><Button size="sm" variant="ghost" disabled={busy} onclick={() => void permanentlyDelete(row)}>Delete forever</Button>
        {:else if row.kind === 'done_task'}<Button size="sm" variant="ghost" disabled={busy} onclick={() => void setStatus(row, 'open')}>Reopen</Button><Button size="sm" variant="ghost" disabled={busy} onclick={() => void setStatus(row, 'done')}>Mark done</Button><Button size="sm" variant="ghost" disabled={busy} onclick={() => void setStatus(row, 'wont')}>Won’t do</Button><Button size="sm" variant="ghost" disabled={busy} onclick={() => void trash(row)}>Trash</Button>
        {:else}<Button size="icon-sm" variant="ghost" aria-label={row.flagColor ? 'Remove flag' : 'Flag task'} disabled={busy} onclick={() => void toggleFlag(row)}><span class="row-flag" class:red={row.flagColor === 'red' || !row.flagColor} class:yellow={row.flagColor === 'yellow'} class:green={row.flagColor === 'green'} class:blue={row.flagColor === 'blue'}>⚑</span></Button><Button size="icon-sm" variant="ghost" aria-label="Add subtask" disabled={busy} onclick={() => beginCreate(row.id)}>＋</Button><Button size="icon-sm" variant="ghost" aria-label="Mark done" disabled={busy} onclick={() => void setStatus(row, 'done')}>✓</Button><Button size="icon-sm" variant="ghost" aria-label="Mark won't do" disabled={busy} onclick={() => void setStatus(row, 'wont')}>⊘</Button><Button size="icon-sm" variant="ghost" aria-label="Move to trash" disabled={busy} onclick={() => void trash(row)}>⌫</Button>{#if !row.parentId && !row.projectId}<Button size="icon-sm" variant="ghost" aria-label="Promote to project" disabled={busy} onclick={() => void promote(row)}>↗</Button>{/if}{/if}
      </div>
      {#if transitionTarget?.id === row.id}<div class="decision" role="group" aria-label="Complete task and subtasks"><span>Open subtasks before marking {transitionStatus === 'done' ? 'done' : 'won’t do'}:</span><Button size="sm" disabled={busy} onclick={() => void finishTransition('done')}>Mark subtasks done</Button><Button size="sm" variant="outline" disabled={busy} onclick={() => void finishTransition('wont')}>Mark subtasks won’t</Button><Button size="sm" variant="ghost" onclick={() => void finishTransition('cancel')}>Cancel</Button></div>{/if}
      {#if trashTarget?.id === row.id}<div class="decision" role="group" aria-label="Trash task and subtasks"><span>Subtasks: reparent or move subtree to Trash</span><Button size="sm" disabled={busy} onclick={() => void finishTrash('reparent')}>Reparent</Button><Button size="sm" variant="outline" disabled={busy} onclick={() => void finishTrash('subtree')}>Trash subtree</Button><Button size="sm" variant="ghost" onclick={() => void finishTrash('cancel')}>Cancel</Button></div>{/if}
    </li>{/each}</ul>{/if}
  {/if}
</section>

<style>
  .tasks-screen{display:grid;gap:18px}.collections,.toolbar,.actions,.row-actions,.decision{display:flex;align-items:center;gap:6px;flex-wrap:wrap}.toolbar{justify-content:space-between}.toolbar :global(input){max-width:360px}.task-list{list-style:none;padding:0;margin:0;display:grid;gap:6px}.task-list li{padding:12px 8px 12px calc(8px + var(--depth)*20px);border-bottom:1px solid var(--border);display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap}.task-copy{min-width:0;display:grid;gap:4px}.task-title{font:inherit;font-weight:600;text-align:left;background:none;color:var(--text);border:0;padding:0;cursor:pointer}.task-copy small,.muted{color:var(--text-muted)}.row-actions{justify-content:flex-end}.decision{width:100%;padding:10px;border:1px solid var(--border);border-radius:8px}.editor{display:grid;gap:16px;max-width:900px}.editor header{display:flex;justify-content:space-between;align-items:center}.editor h2{margin:0}.eyebrow{margin:0 0 5px;color:var(--text-muted);font-size:.78rem;text-transform:uppercase;letter-spacing:.08em}.editor label,.filter{display:grid;gap:6px}.editor textarea,.editor select,.filter select{width:100%;background:var(--surface);color:var(--text);border:1px solid var(--border);border-radius:8px;padding:10px;font:inherit}.selectors{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}.flag-picker{display:flex;align-items:center;gap:10px;border:0;padding:0;margin:0}.flag-picker legend{margin-right:8px}.flag-picker button{width:40px;height:40px;border-radius:999px;background:var(--surface);border:1px solid var(--border);display:grid;place-items:center}.flag-picker button.chosen{outline:2px solid var(--primary);outline-offset:2px}.flag-dot{width:18px;height:18px;border-radius:999px}.flag-dot.red{background:#e56b6f}.flag-dot.yellow{background:#e6c45c}.flag-dot.green{background:#71b58b}.flag-dot.blue{background:#6e9ee8}.error{color:var(--danger,#e28378)}@media(max-width:760px){.task-list li{align-items:flex-start;flex-direction:column}.row-actions{justify-content:flex-start}.selectors{grid-template-columns:1fr}.collections{overflow:auto;flex-wrap:nowrap}.collections :global(button){min-height:42px;white-space:nowrap}}
</style>
