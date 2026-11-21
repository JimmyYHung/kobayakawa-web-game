/**
 * AI 可觀測性：可開關的除錯日誌。
 *
 * 預設關閉，透過 `setAiDebug(true)` 開啟，或在開發者控制台設定
 * `localStorage.ai_debug = '1'` 亦可啟用。會印出 AI 候選動作與評分，
 * 方便調校 AI 強度與手感。
 */

let enabled = false;

export function isAiDebugEnabled(): boolean {
  return enabled || typeof localStorage !== 'undefined' && localStorage.getItem('ai_debug') === '1';
}

export function setAiDebug(value: boolean): void {
  enabled = value;
  if (typeof localStorage !== 'undefined') {
    if (value) localStorage.setItem('ai_debug', '1');
    else localStorage.removeItem('ai_debug');
  }
}

export function aiDebug(msg: string, ...args: unknown[]): void {
  if (!isAiDebugEnabled()) return;
  // eslint-disable-next-line no-console
  console.log(`[AI_DEBUG] ${msg}`, ...args);
}

export function aiDebugCandidates(kind: 'action' | 'bet', legal: unknown[], chosen: unknown): void {
  if (!isAiDebugEnabled()) return;
  // eslint-disable-next-line no-console
  console.log(`[AI_DEBUG] candidates kind=${kind} legal=${JSON.stringify(legal)} chosen=${JSON.stringify(chosen)}`);
}
