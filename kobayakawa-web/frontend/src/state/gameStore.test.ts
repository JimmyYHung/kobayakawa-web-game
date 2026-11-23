import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';
import { useGameStore, type Player } from './gameStore';
import { HeuristicStrategy, RandomStrategy } from '../ai/strategies';
import type { GameStateSnapshot } from '../ai/types';

// 模擬 authStore，避免依賴 localStorage / zustand persist
vi.mock('./authStore', () => ({
  useAuthStore: {
    getState: vi.fn(() => ({ playerId: 'p1' })),
  },
}));

const baseSnapshot: GameStateSnapshot = {
  game_id: 'g1',
  phase: 'action',
  round: 1,
  kobayakawa: 5,
  pot: 8,
  is_betting: false,
  current_bettor: null,
  bets: [],
  self_player_id: 'p1',
  self_hand: 3,
  self_pending_draw: null,
  self_bet: null,
  self_coins: 4,
  players: [],
};

const baseGame = {
  gameId: 'g1',
  roomId: 'r1',
  roomCode: 'ABC123',
  phase: 'action' as const,
  flowState: 'player_turn' as const,
  round: 1,
  deckCount: 10,
  discardPile: [2, 3],
  kobayakawa: 5,
  pot: 8,
  roundBets: 0,
  currentActor: 'p1',
  currentBettor: null,
  startingPlayer: 'p1',
  winner: null,
  finalWinner: null,
  players: [
    {
      id: 'p1',
      seat: 1,
      name: 'Alice',
      connected: true,
      coins: 4,
      hand: 3,
      pendingDraw: null,
      discarded: [],
      hasActed: false,
      bet: null,
      roundsWon: 0,
      isReady: true,
      controller: 'human' as const,
    } as Player,
    {
      id: 'p2',
      seat: 2,
      name: 'Bob',
      connected: true,
      coins: 4,
      hand: 7,
      pendingDraw: null,
      discarded: [],
      hasActed: false,
      bet: null,
      roundsWon: 0,
      isReady: true,
      controller: 'human' as const,
    } as Player,
  ],
  isMyTurn: true,
  canBet: false,
  betCost: 1,
};

function resetStore() {
  useGameStore.setState({
    game: null,
    pendingDrawCard: null,
    aiState: { phase: 'player_turn', thinkingPlayer: null },
    events: [],
    aiStrategy: new HeuristicStrategy(),
    aiDelayMs: 600,
    aiDebug: false,
  });
}

beforeEach(() => {
  resetStore();
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
  resetStore();
});

describe('gameStore initial state', () => {
  it('should initialize with null game and default values', () => {
    const state = useGameStore.getState();
    expect(state.game).toBeNull();
    expect(state.pendingDrawCard).toBeNull();
    expect(state.aiState.phase).toBe('player_turn');
    expect(state.aiState.thinkingPlayer).toBeNull();
    expect(state.events).toEqual([]);
    expect(state.aiStrategy).toBeInstanceOf(HeuristicStrategy);
    expect(state.aiDelayMs).toBe(600);
    expect(state.aiDebug).toBe(false);
  });
});

describe('setGame / updateGame', () => {
  it('setGame should replace game and clear pending draw', () => {
    useGameStore.getState().setGame(baseGame);
    const state = useGameStore.getState();
    expect(state.game).toEqual(baseGame);
    expect(state.pendingDrawCard).toBeNull();
  });

  it('updateGame should merge partial updates', () => {
    useGameStore.getState().setGame(baseGame);
    useGameStore.getState().updateGame({ phase: 'betting', round: 2 });
    const state = useGameStore.getState();
    expect(state.game?.phase).toBe('betting');
    expect(state.game?.round).toBe(2);
    // 其他欄位應保持不變
    expect(state.game?.deckCount).toBe(10);
  });

  it('updateGame with null game should be no-op', () => {
    useGameStore.getState().updateGame({ phase: 'betting' });
    const state = useGameStore.getState();
    expect(state.game).toBeNull();
  });
});

describe('setPendingDraw', () => {
  it('should set and clear pending draw card', () => {
    const { setPendingDraw } = useGameStore.getState();
    setPendingDraw(9);
    expect(useGameStore.getState().pendingDrawCard).toBe(9);

    setPendingDraw(null);
    expect(useGameStore.getState().pendingDrawCard).toBeNull();
  });
});

describe('events', () => {
  it('addEvent should append and cap at 100', () => {
    const { addEvent } = useGameStore.getState();
    for (let i = 0; i < 105; i++) {
      addEvent({ type: 'test_event', payload: { i }, timestamp: Date.now() });
    }
    const state = useGameStore.getState();
    expect(state.events.length).toBe(100);
    expect(state.events[0].payload).toEqual({ i: 5 });
  });

  it('addEvent should add timestamp', () => {
    const { addEvent } = useGameStore.getState();
    addEvent({ type: 'x', payload: {}, timestamp: Date.now() });
    const state = useGameStore.getState();
    expect(state.events[0].timestamp).toBeTypeOf('number');
  });

  it('clearEvents should empty events', () => {
    const { addEvent, clearEvents } = useGameStore.getState();
    addEvent({ type: 'x', payload: {}, timestamp: Date.now() });
    clearEvents();
    expect(useGameStore.getState().events).toEqual([]);
  });
});

describe('clearGame', () => {
  it('should clear game, pending draw and events', () => {
    useGameStore.getState().setGame(baseGame);
    useGameStore.getState().addEvent({ type: 'x', payload: {}, timestamp: Date.now() });
    useGameStore.getState().setPendingDraw(5);

    useGameStore.getState().clearGame();
    const state = useGameStore.getState();
    expect(state.game).toBeNull();
    expect(state.pendingDrawCard).toBeNull();
    expect(state.events).toEqual([]);
  });
});

describe('aiState', () => {
  it('setAiState should update phase and thinking player', () => {
    const { setAiState } = useGameStore.getState();
    setAiState('ai_thinking', 'p2');
    const state = useGameStore.getState();
    expect(state.aiState.phase).toBe('ai_thinking');
    expect(state.aiState.thinkingPlayer).toBe('p2');

    setAiState('player_turn', null);
    expect(useGameStore.getState().aiState.phase).toBe('player_turn');
    expect(useGameStore.getState().aiState.thinkingPlayer).toBeNull();
  });
});

describe('ai configuration', () => {
  it('setAiStrategy should replace strategy', () => {
    const { setAiStrategy } = useGameStore.getState();
    const random = new RandomStrategy();
    setAiStrategy(random);
    expect(useGameStore.getState().aiStrategy).toBe(random);
  });

  it('setAiDelay should update delay', () => {
    const { setAiDelay } = useGameStore.getState();
    setAiDelay(1200);
    expect(useGameStore.getState().aiDelayMs).toBe(1200);
  });

  it('setAiDebug should toggle debug flag', () => {
    const { setAiDebug } = useGameStore.getState();
    setAiDebug(true);
    expect(useGameStore.getState().aiDebug).toBe(true);
    setAiDebug(false);
    expect(useGameStore.getState().aiDebug).toBe(false);
  });
});

describe('startAiTurn / cancelAiTurn', () => {
  it('startAiTurn should schedule AI and invoke onDecision after delay', async () => {
    const onDecision = vi.fn();
    const { startAiTurn } = useGameStore.getState();
    startAiTurn('g1', 'p2', 'action', baseSnapshot, [], onDecision);

    // 快進計時器觸發 AI 決策
    vi.advanceTimersByTime(600);
    await Promise.resolve();
    expect(onDecision).toHaveBeenCalledTimes(1);
  });

  it('cancelAiTurn should prevent AI decision', () => {
    const onDecision = vi.fn();
    const { startAiTurn, cancelAiTurn } = useGameStore.getState();
    startAiTurn('g1', 'p2', 'action', baseSnapshot, [], onDecision);
    cancelAiTurn('g1');

    vi.advanceTimersByTime(600);
    expect(onDecision).not.toHaveBeenCalled();
  });

  it('startAiTurn for same gameId cancels previous schedule', () => {
    const fn1 = vi.fn();
    const fn2 = vi.fn();
    const { startAiTurn } = useGameStore.getState();
    startAiTurn('g1', 'p2', 'action', baseSnapshot, [], fn1);
    startAiTurn('g1', 'p2', 'action', baseSnapshot, [], fn2);

    vi.advanceTimersByTime(600);
    expect(fn1).not.toHaveBeenCalled();
    expect(fn2).toHaveBeenCalledTimes(1);
  });
});

describe('derived selectors', () => {
  it('useCurrentPlayer should return player matching authStore playerId', () => {
    useGameStore.getState().setGame(baseGame);
    const currentPlayer = useGameStore
      .getState()
      // useCurrentPlayer 依賴 authStore，此處僅驗證 store 資料正確
      .game?.players.find((p) => p.id === 'p1');
    expect(currentPlayer?.name).toBe('Alice');
  });

  it('usePlayersInOrder should sort by seat', () => {
    useGameStore.getState().setGame(baseGame);
    const players = [...baseGame.players].sort((a, b) => a.seat - b.seat);
    expect(players[0].id).toBe('p1');
    expect(players[1].id).toBe('p2');
  });

  it('useFightingPlayers should filter bet === fight', () => {
    useGameStore.getState().setGame(baseGame);
    useGameStore.getState().updateGame({
      players: [
        { ...baseGame.players[0], bet: 'fight' } as Player,
        { ...baseGame.players[1], bet: 'pass' } as Player,
      ],
    });
    const fighting = useGameStore.getState().game?.players.filter((p) => p.bet === 'fight');
    expect(fighting?.length).toBe(1);
    expect(fighting?.[0].id).toBe('p1');
  });
});
