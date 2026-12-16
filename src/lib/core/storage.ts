import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
const android = typeof navigator !== 'undefined' && /android/i.test(navigator.userAgent) && '__TAURI_INTERNALS__' in window;
const native = <T>(command: string, args?: Record<string, unknown>) => invoke<T>(`plugin:saf|${command}`, args);
export interface WorkspaceStatus { root: string | null; deviceId: string | null }
export interface TreeEntry { path: string; isDir: boolean; size: number; modifiedMs: number }
export interface IndexSummary { records: number; conflicts: number }
export type ContainerKind = 'area' | 'project';
export type RecordKind = ContainerKind | 'task';
export type RecordFields = Record<string, unknown>;
export interface RecordDocument { kind: RecordKind; id: string; path: string; revision: string; fields: RecordFields; body: string }
export interface RecordSummary { kind: RecordKind; id: string; path: string; title: string; status: string; areaId: string | null; color: string | null; icon: string | null; archived: boolean; created: string | null; modifiedMs: number }
export type TaskFlag = 'red' | 'yellow' | 'green' | 'blue';
export interface TaskSummary { kind: 'task' | 'done_task' | 'trashed_task'; id: string; path: string; title: string; status: string; areaId: string | null; projectId: string | null; parentId: string | null; flagColor: TaskFlag | null; created: string | null; modifiedMs: number }
export type TaskCollection = 'inbox' | 'active' | 'flagged' | 'completed' | 'trash' | 'area' | 'project';
export type ChildTaskAction = 'done' | 'wont' | 'reparent' | 'subtree' | 'cancel';
export const storage = {
  status: () => android ? native<WorkspaceStatus>('workspace_status') : invoke<WorkspaceStatus>('workspace_status'),
  async pickWorkspace(): Promise<WorkspaceStatus | null> {
    if (android) return native<WorkspaceStatus>('pick_workspace');
    const selected = await open({ directory: true, multiple: false });
    return typeof selected === 'string' ? invoke<WorkspaceStatus>('set_workspace', { path: selected }) : null;
  },
  initLayout: () => android ? native<void>('init_layout') : invoke<void>('init_layout'),
  listTree: () => android ? native<TreeEntry[]>('list_tree') : invoke<TreeEntry[]>('list_tree'),
  readText: (path: string): Promise<string> => android ? native<string>('read_text', { path }) : invoke<string>('read_text', { path }),
  writeTextAtomic: (path: string, text: string) => android ? native<void>('write_text_atomic', { path, text }) : invoke<void>('write_text_atomic', { path, text }),
  appendLine: (path: string, line: string) => android ? native<void>('append_line', { path, text: line }) : invoke<void>('append_line', { path, line }),
  moveFile: (from: string, to: string) => android ? native<void>('move_file', { from, to }) : invoke<void>('move_file', { from, to }),
  deleteFile: (path: string) => android ? native<void>('delete_file', { path }) : invoke<void>('delete_file', { path }),
  rebuildIndex: () => invoke<IndexSummary>('rebuild_index'),
  indexSummary: () => invoke<IndexSummary>('index_summary'),
  lookupRecord: (kind: string, id: string) => invoke<unknown | null>('lookup_record', { kind, id }),
  listRecords: (kind: ContainerKind, includeArchived = false, query = '') => invoke<RecordSummary[]>('list_records', { kind, includeArchived, query: query || null }),
  listTasks: (collection: TaskCollection, query = '', areaId: string | null = null, projectId: string | null = null) => invoke<TaskSummary[]>('list_tasks', { collection, query: query || null, areaId, projectId }),
  getRecord: (kind: RecordKind, id: string) => invoke<RecordDocument | null>('get_record', { kind, id }),
  createRecord: (kind: RecordKind, fields: RecordFields, body: string) => invoke<RecordDocument>('create_record', { kind, fields, body }),
  updateRecord: (kind: RecordKind, id: string, fields: RecordFields, body: string, expectedRevision: string, clearFields: string[] = []) => invoke<RecordDocument>('update_record', { kind, id, fields, body, expectedRevision, clearFields }),
  setArchived: (kind: ContainerKind, id: string, archived: boolean, expectedRevision: string) => invoke<RecordDocument>('set_archived', { kind, id, archived, expectedRevision }),
  setTaskFlag: (id: string, flag: TaskFlag | null, expectedRevision: string) => invoke<RecordDocument>('set_task_flag', { id, flag, expectedRevision }),
  transitionTask: (id: string, status: 'open' | 'done' | 'wont', expectedRevision: string, childrenAction: ChildTaskAction | null = null) => invoke<RecordDocument>('transition_task', { id, status, expectedRevision, childrenAction }),
  trashTask: (id: string, expectedRevision: string, childrenAction: ChildTaskAction | null = null) => invoke<void>('trash_task', { id, expectedRevision, childrenAction }),
  restoreTask: (id: string, expectedRevision: string) => invoke<RecordDocument>('restore_task', { id, expectedRevision }),
  permanentlyDeleteTask: (id: string, confirmed: boolean) => invoke<void>('permanently_delete_task', { id, confirmed }),
  promoteTask: (id: string, expectedRevision: string) => invoke<RecordDocument>('promote_task', { id, expectedRevision }),
};
