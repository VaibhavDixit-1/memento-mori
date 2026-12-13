import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { storage } from './storage';
export type AppEvent = 'files-changed' | 'index-rebuilt' | 'folder-changed';
type Handler = (payload: unknown) => void;
const listeners = new Map<AppEvent, Set<Handler>>();
export const events = {
  async subscribe(event: AppEvent, handler: Handler): Promise<() => void> {
    if (event === 'files-changed') {
      const unlisten: UnlistenFn = await listen<string[]>('workspace-files-changed', e => { handler(e.payload); void storage.rebuildIndex().then(summary => events.emit('index-rebuilt', summary)).catch(() => undefined); });
      return unlisten;
    }
    const set = listeners.get(event) ?? new Set<Handler>(); set.add(handler); listeners.set(event, set);
    return () => set.delete(handler);
  },
  emit(event: AppEvent, payload?: unknown) { listeners.get(event)?.forEach(handler => handler(payload)); },
};
