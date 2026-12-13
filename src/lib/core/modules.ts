import type { Component } from 'svelte';
import { storage } from './storage';
import { events } from './events';
import * as notifications from './notifications';
export interface AppContext { storage: typeof storage; records: { lookup: (kind: string, id: string) => Promise<unknown | null> }; events: typeof events; notifications: typeof notifications }
export const appContext: AppContext = { storage, records: { lookup: storage.lookupRecord }, events, notifications };
export interface AppModule { id: string; title: string; order: number; component: Component; icon?: string; onLoad?: (ctx: AppContext) => void | Promise<void> }
const modules = import.meta.glob<{ default?: Component; module?: AppModule }>('../../modules/*/index.ts', { eager: true });
export const appModules: AppModule[] = Object.values(modules).flatMap(entry => {
  const found = entry.module;
  return found ? [found] : [];
}).sort((a,b) => a.order-b.order);
