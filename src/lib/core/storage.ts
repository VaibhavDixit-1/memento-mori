import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
const android = typeof navigator !== 'undefined' && /android/i.test(navigator.userAgent) && '__TAURI_INTERNALS__' in window;
const native = <T>(command: string, args?: Record<string, unknown>) => invoke<T>(`plugin:saf|${command}`, args);
export interface WorkspaceStatus { root: string | null; deviceId: string | null }
export interface TreeEntry { path: string; isDir: boolean; size: number; modifiedMs: number }
export interface IndexSummary { records: number; conflicts: number }
export const storage = {
  status: () => android ? native<WorkspaceStatus>('workspace_status') : invoke<WorkspaceStatus>('workspace_status'),
  async pickWorkspace(): Promise<WorkspaceStatus | null> {
    if (android) return native<WorkspaceStatus>('pick_workspace');
    const selected = await open({ directory: true, multiple: false });
    return typeof selected === 'string' ? invoke<WorkspaceStatus>('set_workspace', { path: selected }) : null;
  },
  initLayout: () => android ? native<void>('init_layout') : invoke<void>('init_layout'),
  listTree: () => android ? native<TreeEntry[]>('list_tree') : invoke<TreeEntry[]>('list_tree'),
  async readText(path: string) { return android ? (await native<{text:string}>('read_text', { path })).text : invoke<string>('read_text', { path }); },
  writeTextAtomic: (path: string, text: string) => android ? native<void>('write_text_atomic', { path, text }) : invoke<void>('write_text_atomic', { path, text }),
  appendLine: (path: string, line: string) => android ? native<void>('append_line', { path, text: line }) : invoke<void>('append_line', { path, line }),
  moveFile: (from: string, to: string) => android ? native<void>('move_file', { from, to }) : invoke<void>('move_file', { from, to }),
  deleteFile: (path: string) => android ? native<void>('delete_file', { path }) : invoke<void>('delete_file', { path }),
  rebuildIndex: () => android ? native<IndexSummary>('rebuild_index') : invoke<IndexSummary>('rebuild_index'),
  indexSummary: () => android ? native<IndexSummary>('index_summary') : invoke<IndexSummary>('index_summary'),
  lookupRecord: (kind: string, id: string) => android ? native<unknown | null>('lookup_record', { kind, id }) : invoke<unknown | null>('lookup_record', { kind, id }),
};
