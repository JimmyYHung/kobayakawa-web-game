import { describe, expect, it, vi } from 'vitest';
import { scheduleAi, cancelAi, cancelAllAi, scheduledCount } from './scheduler';

describe('scheduler', () => {
  it('schedules and runs', async () => {
    vi.useFakeTimers();
    const fn = vi.fn();
    scheduleAi('g1', 10, fn);
    expect(scheduledCount()).toBe(1);
    vi.advanceTimersByTime(10);
    await Promise.resolve();
    expect(fn).toHaveBeenCalled();
    vi.useRealTimers();
  });

  it('cancel prevents run', () => {
    vi.useFakeTimers();
    const fn = vi.fn();
    scheduleAi('g1', 100, fn);
    cancelAi('g1');
    expect(scheduledCount()).toBe(0);
    vi.advanceTimersByTime(200);
    expect(fn).not.toHaveBeenCalled();
    vi.useRealTimers();
  });

  it('new schedule cancels old', () => {
    vi.useFakeTimers();
    const fn1 = vi.fn();
    const fn2 = vi.fn();
    scheduleAi('g1', 100, fn1);
    scheduleAi('g1', 100, fn2);
    vi.advanceTimersByTime(100);
    expect(fn1).not.toHaveBeenCalled();
    expect(fn2).toHaveBeenCalled();
    vi.useRealTimers();
  });

  it('cancelAll clears all', () => {
    vi.useFakeTimers();
    scheduleAi('a', 100, vi.fn());
    scheduleAi('b', 100, vi.fn());
    expect(scheduledCount()).toBe(2);
    cancelAllAi();
    expect(scheduledCount()).toBe(0);
    vi.useRealTimers();
  });
});