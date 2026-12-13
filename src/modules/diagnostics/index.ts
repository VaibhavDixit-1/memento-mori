import Diagnostics from './Diagnostics.svelte';
import type { AppModule } from '$lib/core/modules';
export const module: AppModule = { id: 'diagnostics', title: 'Diagnostics', order: 0, icon: 'wrench', component: Diagnostics };
