/**
 * 內建 AI 策略。
 *
 * - RandomStrategy：隨機挑合法動作，用於基準測試與 smoke 測試。
 * - HeuristicStrategy：啟發式權重評估，優先保留較高牌；小早川較低時更換；
 *   手牌 >= 8 時參戰，否則棄權。
 *
 * 皆為純函數，可單元測試，方便日後換成 Minimax / MCTS。
 */

import type { LegalAction, LegalBet, GameStateSnapshot } from './types';
import { aiDebug, aiDebugCandidates } from './debug';

/** 固定種子的簡易隨機數產生器（可複現，便於測試）。 */
class SimpleRng {
  private state: number;
  constructor(seed: number) {
    this.state = seed >>> 0;
  }
  next(): number {
    // xorshift32
    let x = this.state;
    x ^= x << 13;
    x ^= x >>> 17;
    x ^= x << 5;
    this.state = x >>> 0;
    return (this.state >>> 0) / 0xffffffff;
  }
  pick<T>(arr: T[]): T {
    return arr[Math.floor(this.next() * arr.length)];
  }
}

export class RandomStrategy {
  private readonly seed: number;
  constructor(seed = 1) {
    this.seed = seed;
  }
  name(): string {
    return 'random';
  }
  chooseAction(_snapshot: GameStateSnapshot, legal: LegalAction[]): LegalAction {
    const rng = new SimpleRng(this.seed);
    const chosen = legal.length ? rng.pick(legal) : 'draw_and_discard_first';
    aiDebugCandidates('action', legal, chosen);
    aiDebug('strategy=random choose_action=%o', chosen);
    return chosen;
  }
  chooseBet(_snapshot: GameStateSnapshot, legal: LegalBet[]): LegalBet {
    const rng = new SimpleRng(this.seed);
    const chosen = legal.length ? rng.pick(legal) : 'pass';
    aiDebugCandidates('bet', legal, chosen);
    aiDebug('strategy=random choose_bet=%o', chosen);
    return chosen;
  }
}

/**
 * HeuristicStrategy：
 * - Action：若有待處理的抽牌，較大者保留；否則若小早川 <= 3 則更換；
 *   否則先抽牌。
 * - Bet：手牌 >= 8 則參戰，否則棄權。
 */
export class HeuristicStrategy {
  name(): string {
    return 'heuristic';
  }
  chooseAction(snapshot: GameStateSnapshot, legal: LegalAction[]): LegalAction {
    let chosen: LegalAction;

    if (snapshot.self_pending_draw !== null) {
      const hand = snapshot.self_hand ?? 0;
      const drawn = snapshot.self_pending_draw;
      chosen = drawn >= hand ? 'draw_and_discard_keep_drawn' : 'draw_and_discard_keep_hand';
      aiDebug('strategy=heuristic choose_action=%o (hand=%o drawn=%o)', chosen, hand, drawn);
    } else if (
      legal.includes('replace_kobayakawa') &&
      (snapshot.kobayakawa ?? 0) <= 3
    ) {
      chosen = 'replace_kobayakawa';
      aiDebug('strategy=heuristic choose_action=%o (kobayakawa=%o)', chosen, snapshot.kobayakawa);
    } else {
      chosen = 'draw_and_discard_first';
      aiDebug('strategy=heuristic choose_action=%o', chosen);
    }

    aiDebugCandidates('action', legal, chosen);
    return chosen;
  }

  chooseBet(snapshot: GameStateSnapshot, _legal: LegalBet[]): LegalBet {
    const hand = snapshot.self_hand ?? 0;
    const chosen: LegalBet = hand >= 8 ? 'fight' : 'pass';
    aiDebug('strategy=heuristic choose_bet=%o (hand=%o)', chosen, hand);
    aiDebugCandidates('bet', _legal, chosen);
    return chosen;
  }
}
