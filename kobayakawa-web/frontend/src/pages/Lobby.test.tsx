import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, cleanup } from '@testing-library/react';
import Lobby from './Lobby';

vi.mock('../api/client', () => ({
  roomApi: {
    getByCode: vi.fn(),
    setReady: vi.fn(),
    startGame: vi.fn(),
    leave: vi.fn(),
    joinAi: vi.fn(),
    updateSettings: vi.fn(),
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
}));
vi.mock('react-router-dom', () => ({
  useParams: vi.fn(),
  useNavigate: vi.fn(() => vi.fn()),
}));

import { roomApi } from '../api/client';
import { useAuthStore } from '../state/authStore';
import { useWebSocket } from '../ws/client';
import { useParams, useNavigate } from 'react-router-dom';

const mockUseParams = vi.mocked(useParams);
const mockUseNavigate = vi.mocked(useNavigate);
const mockUseAuthStore = vi.mocked(useAuthStore);
const mockUseWebSocket = vi.mocked(useWebSocket);

const baseRoom = {
  id: 'room-1',
  code: 'ABCD',
  host_player_id: 'p1',
  status: 'waiting',
  max_players: 4,
  settings: {
    keep_starting_player_on_no_bet: false,
    final_tiebreaker: 'host' as const,
    adjust_pot_at_round_7: false,
  },
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  player_count: 1,
};

function renderLobby(overrides: {
  roomCode?: string;
  playerId?: string;
  roomId?: string;
  token?: string;
  room?: typeof baseRoom | null;
} = {}) {
  const {
    roomCode = 'ABCD',
    playerId = 'p1',
    roomId = 'room-1',
    token = 'tok',
    room = null,
  } = overrides;

  mockUseParams.mockReturnValue({ roomCode });
  mockUseNavigate.mockReturnValue(vi.fn() as any);
  mockUseAuthStore.mockReturnValue({
    playerId,
    roomId,
    token,
    clearAuth: vi.fn(),
  });
  mockUseWebSocket.mockReturnValue({
    connect: vi.fn(),
    disconnect: vi.fn(),
    send: vi.fn(),
    on: vi.fn(() => vi.fn()),
    onAny: vi.fn(() => vi.fn()),
    isConnected: vi.fn(() => false),
  } as any);

  (roomApi.getByCode as ReturnType<typeof vi.fn>).mockResolvedValue(room);
  (roomApi.setReady as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
  (roomApi.startGame as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
  (roomApi.leave as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
  (roomApi.joinAi as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
  (roomApi.updateSettings as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);

  return render(<Lobby />);
}

beforeEach(() => {
  vi.clearAllMocks();
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe('Lobby page', () => {
  it('房間不存在時顯示錯誤與返回首頁按鈕', async () => {
    (roomApi.getByCode as ReturnType<typeof vi.fn>).mockResolvedValue(null);
    renderLobby({ room: null });

    await screen.findByText(/房間不存在或已結束/);
    expect(screen.getByRole('button', { name: /返回首頁/ })).toBeDefined();
  });

  it('房間載入後顯示房間代碼', async () => {
    renderLobby({ room: baseRoom });

    await screen.findByText(/房間 ABCD/);
  });

  it('非玩家房主顯示 準備狀態 與 準備完成按鈕', async () => {
    const room = { ...baseRoom, host_player_id: 'other' };
    renderLobby({ room, playerId: 'p1' });

    await screen.findByText(/準備狀態/);
    expect(screen.getByRole('button', { name: /準備完成/ })).toBeDefined();
  });

  it('點擊 準備完成 呼叫 roomApi.setReady', async () => {
    const room = { ...baseRoom, host_player_id: 'other' };
    renderLobby({ room, playerId: 'p1' });

    await screen.findByRole('button', { name: /準備完成/ });
    fireEvent.click(screen.getByRole('button', { name: /準備完成/ }));

    await new Promise((r) => setTimeout(r, 0));
    expect(roomApi.setReady).toHaveBeenCalledWith('room-1', 'p1', true);
  });

  it('房主顯示 設定 與 開始遊戲 按鈕，且開始遊戲因人數不足而 disabled', async () => {
    renderLobby({ room: baseRoom, playerId: 'p1' });

    await screen.findByRole('button', { name: /設定/ });
    const startBtn = screen.getByRole('button', { name: /開始遊戲/ }) as HTMLButtonElement;
    expect(startBtn.disabled).toBe(true);
  });

  it('點擊 加入 AI 呼叫 roomApi.joinAi', async () => {
    const room = { ...baseRoom, host_player_id: 'p1', player_count: 2 };
    renderLobby({ room, playerId: 'p1' });

    await screen.findByRole('button', { name: /加入 隨機 AI/ });
    const aiBtn = screen.getAllByRole('button', { name: /加入/ })[0];
    fireEvent.click(aiBtn);

    await new Promise((r) => setTimeout(r, 0));
    expect(roomApi.joinAi).toHaveBeenCalledWith('ABCD', 0);
  });

  it('copy 邀請連結呼叫 navigator.clipboard.writeText', async () => {
    const writeText = vi.fn();
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      writable: true,
      configurable: true,
    });

    renderLobby({ room: baseRoom, playerId: 'p1' });

    await screen.findByRole('button', { name: /複製邀請連結/ });
    fireEvent.click(screen.getByRole('button', { name: /複製邀請連結/ }));

    await new Promise((r) => setTimeout(r, 0));
    expect(writeText).toHaveBeenCalledTimes(1);
  });
});
