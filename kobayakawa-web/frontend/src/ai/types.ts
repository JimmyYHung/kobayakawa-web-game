/**
 * AI 決策層的型別定義。
 *
 * 設計原則：
 * - 輸入：唯讀的 GameStateSnapshot 與合法動作清單（LegalAction / LegalBet）。
 * - 輸出：選定的動作，不執行任何副作用（動畫、音效、狀態更新皆由呼叫端負責）。
 * - 可替換：實作 AiStrategy 即可換成 Minimax / MCTS / 權重評估等演算法。
 */

import type { BetDecision } from '../api/client';

export type PlayerController = 'human' | 'ai';

export interface AiPlayerView {
  id: string;
  seat: number;
  coins: number;
  has_acted: boolean;
  bet: BetDecision | null;
  is_ai: boolean;
  hand_visible: number | null;
}

/**
 * 唯讀快照，交給 AI 策略做決策。
 * 其他玩家的手牌為 null（資訊隔離）。
 */
export interface GameStateSnapshot {
  game_id: string;
  phase: 'lobby' | 'setup' | 'action' | 'betting' | 'reveal' | 'resolution' | 'roundEnd' | 'finished';
  round: number;
  kobayakawa: number | null;
  pot: number;
  is_betting: boolean;
  current_bettor: string | null;
  bets: Array<[string, BetDecision]>;
  self_player_id: string;
  self_hand: number | null;
  self_pending_draw: number | null;
  self_bet: BetDecision | null;
  self_coins: number;
  players: AiPlayerView[];
}

/** Action 階段 AI 可選的合法動作。 */
export type LegalAction =
  | 'draw_and_discard_first'
  | 'draw_and_discard_keep_hand'
  | 'draw_and_discard_keep_drawn'
  | 'replace_kobayakawa';

/** Betting 階段 AI 可選的合法下注。 */
export type LegalBet = 'fight' | 'pass';

/** AI 策略輸出。 */
export type AiDecision = { kind: 'action'; action: LegalAction } | { kind: 'bet'; bet: LegalBet };

/**
 * AI 決策介面。
 * 所有方法皆為純函數：不存狀態、不呼叫 API、不觸發副作用。
 */
export interface AiStrategy {
  name(): string;
  chooseAction(snapshot: GameStateSnapshot, legal: LegalAction[]): LegalAction;
  chooseBet(snapshot: GameStateSnapshot, legal: LegalBet[]): LegalBet;
}
