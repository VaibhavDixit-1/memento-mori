import { describe, expect, it } from 'vitest';
import { listWindow } from './list-window';
describe('listWindow', () => {
  it('bounds the visible range and adds overscan', () => {
    expect(listWindow(5000, 1000, 400, 40, 5)).toEqual({ start: 20, end: 40 });
  });
  it('clamps at both ends', () => {
    expect(listWindow(10, 0, 100, 20, 4)).toEqual({ start: 0, end: 9 });
    expect(listWindow(10, 10000, 100, 20, 4)).toEqual({ start: 10, end: 10 });
  });
});
