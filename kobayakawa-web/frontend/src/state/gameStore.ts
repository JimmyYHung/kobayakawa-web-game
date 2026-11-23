import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { useAuthStore } from './authStore';
import { shouldLogStateChanges } from '../config/debug';
import {
  scheduleAi,
  cancelAi,
  HeuristicStrategy,
  setAiDebug,
  isAiDebugEnabled,
  type AiStrategy,
} from '../ai';

export interface Card {
  value: number;
}

export interface Player {
  id: string;
  seat: number;
  name: string;
  connected: boolean;
  coins: number;
  hand: number | null;
  pendingDraw: number | null;
  discarded: number[];
  hasActed: boolean;
  bet: 'fight' | 'pass' | null;
  roundsWon: number;
  isReady: boolean;
  controller: 'human' | 'ai';
}

export interface GameState {
  gameId: string;
  roomId: string;
  roomCode: string;
  phase: 'lobby' | 'setup' | 'action' | 'betting' | 'reveal' | 'resolution' | 'roundEnd' | 'finished';
  flowState: 'player_turn' | 'ai_thinking' | 'ai_acting' | 'game_over';
  round: number;
  deckCount: number;
  discardPile: number[];
  kobayakawa: number | null;
  pot: number;
  roundBets: number;
  currentActor: string | null;
  currentBettor: string | null;
  startingPlayer: string | null;
  winner: string | null;
  finalWinner: string | null;
  players: Player[];
  isMyTurn: boolean;
  canBet: boolean;
  betCost: number;
}

interface GameStoreState {
  game: GameState | null;
  pendingDrawCard: number | null;
  aiState: {
    phase: 'player_turn' | 'ai_thinking' | 'ai_acting' | 'game_over';
    thinkingPlayer: string | null;
  };
  events: GameEvent[];
  /** 目前啟用的 AI 策略（預設 Heuristic）。 */
  aiStrategy: AiStrategy;
  /** AI 決策延遲（毫秒），用於模擬思考時間與動畫間隔。 */
  aiDelayMs: number;
  /** AI 除錯開關。 */
  aiDebug: boolean;
  setGame: (game: GameState) => void;
  updateGame: (updates: Partial<GameState>) => void;
  setPendingDraw: (card: number | null) => void;
  addEvent: (event: GameEvent) => void;
  clearEvents: () => void;
  clearGame: () => void;
  /** Called by the page when an AI turn begins (from flow_state / debug overlay). */
  setAiState: (phase: GameStoreState['aiState']['phase'], thinkingPlayer: string | null) => void;
  /** 切換 AI 策略（供測試或除錯面板使用）。 */
  setAiStrategy: (strategy: AiStrategy) => void;
  /** 設定 AI 決策延遲。 */
  setAiDelay: (ms: number) => void;
  /** 開啟/關閉 AI 除錯日誌。 */
  setAiDebug: (enabled: boolean) => void;
  /**
   * 排程一個 AI 回合。
   *
   * @param gameId 綁定生命週期，unmount/restart 時會自動取消。
   * @param actorId 正在思考的 AI 玩家 id（用於 debug 顯示）。
   * @param kind 'action' | 'bet'。
   * @param snapshot 唯讀遊戲狀態快照。
   * @param legal 合法動作清單。
   * @param onDecision 選出動作後由呼叫端執行（發 API、更新狀態等），回傳 Promise。
   */
  startAiTurn: (
    gameId: string,
    actorId: string | null,
    kind: 'action' | 'bet',
    snapshot: Parameters<AiStrategy['chooseAction']>[0],
    legal: unknown[],
    onDecision: (decision: unknown) => void | Promise<void>,
  ) => void;
  /** 取消指定遊戲的 pending AI 工作（restart / modeChange / unmount）。 */
  cancelAiTurn: (gameId: string) => void;
}

export interface GameEvent {
  type: string;
  payload: unknown;
  timestamp: number;
}

export const useGameStore = create<GameStoreState>()(
  subscribeWithSelector((set, get) => ({
    game: null,
    pendingDrawCard: null,
    aiState: {
      phase: 'player_turn',
      thinkingPlayer: null,
    },
    events: [],
    aiStrategy: new HeuristicStrategy(),
    aiDelayMs: 600,
    aiDebug: isAiDebugEnabled(),
    setGame: (game) => {
      if (shouldLogStateChanges()) {
        console.log('[gameStore] setGame called with:', game);
        console.log('[gameStore] Players after setGame:', game.players.map(p => ({ name: p.name, bet: p.bet })));
      }
      set({ game, pendingDrawCard: null, aiState: { phase: 'player_turn', thinkingPlayer: null } });
    },
    updateGame: (updates) =>
      set((state) => ({
        game: state.game ? { ...state.game, ...updates } : null,
      })),
    setPendingDraw: (card) => set({ pendingDrawCard: card }),
    addEvent: (event) =>
      set((state) => ({
        events: [...state.events, { ...event, timestamp: Date.now() }].slice(-100),
      })),
    clearEvents: () => set({ events: [] }),
    clearGame: () => set({ game: null, pendingDrawCard: null, events: [] }),
    setAiState: (phase, thinkingPlayer) =>
      set({ aiState: { phase, thinkingPlayer } }),
    setAiStrategy: (strategy) => set({ aiStrategy: strategy }),
    setAiDelay: (ms) => set({ aiDelayMs: ms }),
    setAiDebug: (enabled) => {
      setAiDebug(enabled);
      set({ aiDebug: enabled });
    },
    startAiTurn: (gameId, actorId, kind, snapshot, legal, onDecision) => {
      // 取消同一遊戲之前的 pending AI 工作（生命週期綁定，避免競態）。
      cancelAi(gameId);
      const delay = get().aiDelayMs;
      const strategy = get().aiStrategy;
      const debug = get().aiDebug;

      scheduleAi(gameId, delay, (signal) => {
        if (signal.aborted) return;

        let decision: unknown;
        if (kind === 'action') {
          decision = strategy.chooseAction(snapshot, legal as never[]);
        } else {
          decision = strategy.chooseBet(snapshot, legal as never[]);
        }

        if (debug) {
          // eslint-disable-next-line no-console
          console.log(
            `[AI_DEBUG] game=${gameId} actor=${actorId ?? '-'} kind=${kind} strategy=${strategy.name()} decision=${JSON.stringify(decision)}`,
          );
        }

        if (signal.aborted) return;
        onDecision(decision);
      });
    },
    cancelAiTurn: (gameId) => {
      cancelAi(gameId);
    },
  }))
);

// Selectors for common derived state
export const useCurrentPlayer = () =>
  useGameStore((state) => {
    if (!state.game) return null;
    const authStore = useAuthStore.getState();
    return state.game.players.find((p) => p.id === authStore.playerId) || null;
  });

export const useCurrentActor = () =>
  useGameStore((state) => {
    if (!state.game || !state.game.currentActor) return null;
    return state.game.players.find((p) => p.id === state.game!.currentActor) || null;
  });

export const usePlayersInOrder = () =>
  useGameStore((state) => {
    if (!state.game) return [];
    return [...state.game.players].sort((a, b) => a.seat - b.seat);
  });

export const useFightingPlayers = () =>
  useGameStore((state) => {
    if (!state.game) return [];
    return state.game.players.filter((p) => p.bet === 'fight');
  });

export const useCurrentBettor = () =>
  useGameStore((state) => {
    if (!state.game || !state.game.currentBettor) return null;
    return state.game.players.find((p) => p.id === state.game!.currentBettor) || null;
  });

export const useAiPhase = () => useGameStore((state) => state.aiState.phase);
export const useAiThinkingPlayer = () => useGameStore((state) => state.aiState.thinkingPlayer);

/** True when any AI is currently thinking or acting. */
export const useIsAiActive = () =>
  useGameStore((state) =>
    state.aiState.phase === 'ai_thinking' || state.aiState.phase === 'ai_acting'
  );
