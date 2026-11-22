import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, cleanup } from '@testing-library/react';
import GameRoom from './GameRoom';

vi.mock('../api/client', () => ({
  gameApi: {
    action: vi.fn(),
    bet: vi.fn(),
    getState: vi.fn(),
  },
}));
vi.mock('../state/authStore', () => ({
  useAuthStore: vi.fn(),
}));
vi.mock('../ws/client', () => ({
  useWebSocket: vi.fn(() => ({
    connect: vi.fn(),
    disconnect: vi.fn(),
    on: vi.fn(() => vi.fn()),
  })),
  wsClient: {
    on: vi.fn(() => vi.fn()),
  },
}));
vi.mock('../state/gameStore', () => ({
  useGameStore: vi.fn(),
  useCurrentPlayer: vi.fn(),
  usePlayersInOrder: vi.fn(() => []),
  useAiPhase: vi.fn(() => 'player_turn'),
  useAiThinkingPlayer: vi.fn(() => null),
  useIsAiActive: vi.fn(() => false),
}));
vi.mock('react-router-dom', () => ({
  useParams: vi.fn(),
  useNavigate: vi.fn(() => vi.fn()),
}));

import { gameApi } from '../api/client';
import { useAuthStore } from '../state/authStore';
import { useWebSocket } from '../ws/client';
import {
  useGameStore,
  useCurrentPlayer,
  usePlayersInOrder,
  useAiPhase,
  useAiThinkingPlayer,
  useIsAiActive,
} from '../state/gameStore';
import { useParams, useNavigate } from 'react-router-dom';

const mockUseParams = vi.mocked(useParams);
const mockUseNavigate = vi.mocked(useNavigate);
const mockUseAuthStore = vi.mocked(useAuthStore);
const mockUseWebSocket = vi.mocked(useWebSocket);
const mockUseGameStore = vi.mocked(useGameStore);
const mockUseCurrentPlayer = vi.mocked(useCurrentPlayer);
const mockUsePlayersInOrder = vi.mocked(usePlayersInOrder);
const mockUseAiPhase = vi.mocked(useAiPhase);
const mockUseAiThinkingPlayer = vi.mocked(useAiThinkingPlayer);
const mockUseIsAiActive = vi.mocked(useIsAiActive);

const basePlayer = {
  id: 'p1',
  seat: 1,
  name: 'Alice',
  connected: true,
  coins: 10,
  hand: 7,
  pendingDraw: null,
  discarded: [],
  hasActed: false,
  bet: null,
  roundsWon: 0,
  isReady: true,
  controller: 'human' as const,
};

type GamePhase = 'lobby' | 'setup' | 'action' | 'betting' | 'reveal' | 'resolution' | 'roundEnd' | 'finished';
type FlowState = 'player_turn' | 'ai_thinking' | 'ai_acting' | 'game_over';

const baseGameState = {
  gameId: 'g1',
  roomId: 'room-1',
  phase: 'action' as GamePhase,
  flowState: 'player_turn' as FlowState,
  round: 1,
  deckCount: 40,
  discardPile: [],
  kobayakawa: 5,
  pot: 0,
  roundBets: 0,
  currentActor: 'p1',
  currentBettor: null,
  startingPlayer: 'p1',
  winner: null,
  finalWinner: null as string | null,
  players: [basePlayer],
  isMyTurn: true,
  canBet: false,
  betCost: 1,
};

function renderGameRoom(overrides: {
  gameId?: string;
  playerId?: string;
  roomId?: string;
  token?: string;
  game?: typeof baseGameState | null;
  currentPlayer?: typeof basePlayer | null;
  playersInOrder?: typeof basePlayer[];
  aiPhase?: FlowState;
  aiThinkingPlayer?: string | null;
  isAiActive?: boolean;
  pendingDrawCard?: number | null;
} = {}) {
  const {
    gameId = 'g1',
    playerId = 'p1',
    roomId = 'room-1',
    token = 'tok',
    game = null,
    currentPlayer = null,
    playersInOrder = game ? game.players : [],
    aiPhase = 'player_turn' as FlowState,
    aiThinkingPlayer = null,
    isAiActive = false,
    pendingDrawCard = null,
  } = overrides;

  mockUseParams.mockReturnValue({ gameId });
  mockUseNavigate.mockReturnValue(vi.fn() as any);
  mockUseAuthStore.mockReturnValue({
    playerId,
    roomId,
    token,
  });
  mockUseWebSocket.mockReturnValue({
    connect: vi.fn(),
    disconnect: vi.fn(),
    send: vi.fn(),
    on: vi.fn(() => vi.fn()),
    onAny: vi.fn(() => vi.fn()),
    isConnected: vi.fn(() => false),
  } as any);

  const storeState = {
    game,
    pendingDrawCard,
    aiState: { phase: aiPhase, thinkingPlayer: aiThinkingPlayer },
    setGame: vi.fn(),
    updateGame: vi.fn(),
    setPendingDraw: vi.fn(),
    setAiState: vi.fn(),
  };
  mockUseGameStore.mockImplementation((selector: any) => {
    if (selector) {
      return selector(storeState);
    }
    return undefined;
  });
  mockUseGameStore.getState = vi.fn().mockReturnValue(storeState);
  mockUseCurrentPlayer.mockReturnValue(currentPlayer);
  mockUsePlayersInOrder.mockReturnValue(playersInOrder);
  mockUseAiPhase.mockReturnValue(aiPhase);
  mockUseAiThinkingPlayer.mockReturnValue(aiThinkingPlayer);
  mockUseIsAiActive.mockReturnValue(isAiActive);

  (gameApi.action as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
  (gameApi.bet as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
  (gameApi.getState as ReturnType<typeof vi.fn>).mockResolvedValue(game);

  return render(<GameRoom />);
}

beforeEach(() => {
  vi.clearAllMocks();
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe('GameRoom page', () => {
  it('遊戲不存在時顯示 遊戲不存在 與 返回大廳 按鈕', async () => {
    renderGameRoom({ game: null, currentPlayer: null });

    await screen.findByText(/遊戲不存在/);
    expect(screen.getByRole('button', { name: /返回大廳/ })).toBeDefined();
  });

  it('遊戲載入後顯示回合與階段', async () => {
    renderGameRoom({ game: baseGameState, currentPlayer: basePlayer });

    await screen.findByText(/第 1 \/ 7 回合/);
    expect(screen.getByText(/行動階段/)).toBeDefined();
  });

  it('顯示中央獎池與小早川牌', async () => {
    renderGameRoom({ game: baseGameState, currentPlayer: basePlayer });

    await screen.findByText(/中央獎池/);
    const potValues = screen.getAllByText(/金幣/);
    expect(potValues.some((el) => el.textContent === '0 金幣')).toBe(true);
    expect(screen.getAllByText(/^小早川$/).length).toBeGreaterThan(0);
  });

  it('輪到自己且未抽牌時顯示 抽牌並棄牌 與 更換小早川 按鈕', async () => {
    renderGameRoom({ game: baseGameState, currentPlayer: basePlayer });

    await screen.findByText(/抽牌並棄牌/);
    expect(screen.getByRole('button', { name: /抽牌並棄牌/ })).toBeDefined();
    expect(screen.getByRole('button', { name: /更換小早川/ })).toBeDefined();
  });

  it('點擊 抽牌並棄牌 呼叫 gameApi.action', async () => {
    renderGameRoom({ game: baseGameState, currentPlayer: basePlayer });

    await screen.findByRole('button', { name: /抽牌並棄牌/ });
    fireEvent.click(screen.getByRole('button', { name: /抽牌並棄牌/ }));

    await new Promise((r) => setTimeout(r, 0));
    expect(gameApi.action).toHaveBeenCalledWith(
      'g1',
      'p1',
      expect.objectContaining({
        action: { type: 'draw_and_discard', keep: null },
      }),
      expect.any(AbortSignal)
    );
  });

  it('下注階段顯示 參戰 與 棄權 按鈕', async () => {
    const game: typeof baseGameState = { ...baseGameState, phase: 'betting', canBet: true };
    const player = { ...basePlayer, bet: null };
    renderGameRoom({
      game,
      currentPlayer: player,
      playersInOrder: [player],
      aiPhase: 'player_turn' as FlowState,
    });

    await screen.findByText(/下注階段/);
    expect(screen.getByRole('button', { name: /參戰/ })).toBeDefined();
    expect(screen.getByRole('button', { name: /棄權/ })).toBeDefined();
  });

  it('點擊 參戰 呼叫 gameApi.bet', async () => {
    const game: typeof baseGameState = { ...baseGameState, phase: 'betting', canBet: true };
    const player = { ...basePlayer, bet: null };
    renderGameRoom({
      game,
      currentPlayer: player,
      playersInOrder: [player],
      aiPhase: 'player_turn' as FlowState,
    });

    await screen.findByRole('button', { name: /參戰/ });
    fireEvent.click(screen.getByRole('button', { name: /參戰/ }));

    await new Promise((r) => setTimeout(r, 0));
    expect(gameApi.bet).toHaveBeenCalledWith(
      'g1',
      'p1',
      expect.objectContaining({ decision: 'fight' }),
      expect.any(AbortSignal)
    );
  });

  it('遊戲結束時顯示 遊戲結束 與 再玩一場 按鈕', async () => {
    const game: typeof baseGameState = { ...baseGameState, phase: 'finished', finalWinner: 'p1' as string | null };
    renderGameRoom({ game, currentPlayer: basePlayer });

    await screen.findAllByText(/^遊戲結束$/);
    expect(screen.getByRole('button', { name: /再玩一場/ })).toBeDefined();
  });

  it('AI 思考中顯示 遮罩', async () => {
    const game: typeof baseGameState = { ...baseGameState, flowState: 'ai_thinking' };
    renderGameRoom({
      game,
      currentPlayer: basePlayer,
      aiPhase: 'ai_thinking' as FlowState,
      aiThinkingPlayer: 'Bob',
      isAiActive: true,
    });

    await screen.findAllByText(/AI 思考中/);
    expect(screen.getAllByText(/AI 思考中/).length).toBeGreaterThan(0);
  });
});
