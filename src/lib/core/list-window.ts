export interface ListWindow { start: number; end: number }
export function listWindow(itemCount: number, scrollTop: number, viewportHeight: number, rowHeight: number, overscan = 8): ListWindow {
  const start = Math.min(itemCount, Math.max(0, Math.floor(scrollTop / rowHeight) - overscan));
  const end = Math.min(itemCount, Math.ceil((scrollTop + viewportHeight) / rowHeight) + overscan);
  return { start, end };
}
