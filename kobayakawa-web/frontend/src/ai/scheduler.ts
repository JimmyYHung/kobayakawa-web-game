/**
 * AI 非同步排程器，綁定單一遊戲實例的生命週期。
 *
 * 每筆排程的 AI 回合會建立一個 AbortController；在 restart、
 * modeChange 或 unmount 時呼叫 `cancel(gameId)` 即可中止該遊戲所有
 * 尚未執行的 AI 延遲，杜絕競態條件與 stale 狀態異動。
 *
 * 設計：
 * - 每個 gameId 最多保留一個 pending 處理（新排程會取消舊的）。
 * - `schedule(gameId, delay, fn)`：delay 後執行 fn；若 gameId 已有 pending，先 cancel。
 * - `cancel(gameId)`：中止指定遊戲的 pending AI 工作。
 * - `cancelAll()`：中止所有遊戲（伺服器關閉 / 頁面卸載）。
 */

// clearTimeout accepts both DOM `number` and Node `Timeout` handles; use a
// single concrete handle type instead of ReturnType<typeof setTimeout>.
type TimerHandle = Parameters<typeof clearTimeout>[0];

type Pending = {
  controller: AbortController;
  timer: TimerHandle;
};

const pending = new Map<string, Pending>();

/** 取消指定遊戲的 pending AI 工作。安全於無 pending 時呼叫。 */
export function cancelAi(gameId: string): void {
  const p = pending.get(gameId);
  if (p) {
    p.controller.abort();
    clearTimeout(p.timer);
    pending.delete(gameId);
  }
}

/** 取消所有遊戲的 pending AI 工作（頁面卸載 / 伺服器關閉）。 */
export function cancelAllAi(): void {
  for (const [, p] of pending) {
    p.controller.abort();
    clearTimeout(p.timer);
  }
  pending.clear();
}

/**
 * 排程 AI 工作。
 * - `delay` 毫秒後執行 `fn`，除非在此之前被 `cancel(gameId)` 或 `cancelAll()` 中止。
 * - 回傳一個可在 fn 內檢查的 abort signal，fn 應在存取共享狀態前檢查 `signal.aborted`。
 */
export function scheduleAi(
  gameId: string,
  delay: number,
  fn: (signal: AbortSignal) => void | Promise<void>,
): void {
  // 同一遊戲只保留一個 pending 排程。
  cancelAi(gameId);

  const controller = new AbortController();
  const timer = setTimeout(async () => {
    if (controller.signal.aborted) {
      pending.delete(gameId);
      return;
    }
    try {
      await fn(controller.signal);
    } catch (err) {
      if ((err as DOMException).name === 'AbortError') {
        // 中止，靜默忽略。
        return;
      }
      // eslint-disable-next-line no-console
      console.error('[AI_DEBUG] ai task error:', err);
    } finally {
      pending.delete(gameId);
    }
  }, delay);

  pending.set(gameId, { controller, timer });
}

/** 目前 pending 的遊戲數量（僅用於除錯/斷言）。 */
export function scheduledCount(): number {
  return pending.size;
}
