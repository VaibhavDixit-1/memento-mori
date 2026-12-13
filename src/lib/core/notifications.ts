import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';
const timers = new Map<number, number>();
let nextId = 1;
export async function requestNotificationPermission(): Promise<boolean> {
  return await isPermissionGranted() || (await requestPermission()) === 'granted';
}
export async function scheduleNotification(title: string, body: string, delaySeconds = 5): Promise<number> {
  if (!(await requestNotificationPermission())) throw new Error('Notification permission was not granted');
  const id = nextId++;
  const timer = window.setTimeout(() => { timers.delete(id); void sendNotification({ title, body }); }, Math.max(0, delaySeconds) * 1000);
  timers.set(id, timer);
  return id;
}
export function cancelNotification(id: number): void { const timer=timers.get(id); if(timer!==undefined){window.clearTimeout(timer);timers.delete(id)} }
export function cancelAllNotifications(): void { for(const id of timers.keys()) cancelNotification(id); }
