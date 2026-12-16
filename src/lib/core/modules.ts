import type { Component } from 'svelte';
import { storage } from './storage';
import { events } from './events';
import * as notifications from './notifications';
export interface AppContext { storage: typeof storage; records: Pick<typeof storage, 'listRecords' | 'listTasks' | 'getRecord' | 'createRecord' | 'updateRecord' | 'setArchived' | 'lookupRecord' | 'setTaskFlag' | 'transitionTask' | 'trashTask' | 'restoreTask' | 'permanentlyDeleteTask' | 'promoteTask'>; events: typeof events; notifications: typeof notifications }
export const appContext: AppContext = { storage, records: { listRecords: storage.listRecords, listTasks: storage.listTasks, getRecord: storage.getRecord, createRecord: storage.createRecord, updateRecord: storage.updateRecord, setArchived: storage.setArchived, lookupRecord: storage.lookupRecord, setTaskFlag: storage.setTaskFlag, transitionTask: storage.transitionTask, trashTask: storage.trashTask, restoreTask: storage.restoreTask, permanentlyDeleteTask: storage.permanentlyDeleteTask, promoteTask: storage.promoteTask }, events, notifications };
export interface AppModule { id: string; title: string; order: number; component: Component; icon?: string; onLoad?: (ctx: AppContext) => void | Promise<void> }
const modules = import.meta.glob<{ default?: Component; module?: AppModule }>('../../modules/*/index.ts', { eager: true });
export const appModules: AppModule[] = Object.values(modules).flatMap(entry => {
  const found = entry.module;
  return found ? [found] : [];
}).sort((a,b) => a.order-b.order);
