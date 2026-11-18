import { create } from 'zustand';
import { persist } from 'zustand/middleware';

interface Player {
  id: string;
  name: string;
  seat: number;
  roomId: string;
  token: string;
}

interface AuthState {
  player: Player | null;
  playerId: string | null;
  roomId: string | null;
  token: string | null;
  setAuth: (player: Player) => void;
  clearAuth: () => void;
  updatePlayer: (updates: Partial<Player>) => void;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set) => ({
      player: null,
      playerId: null,
      roomId: null,
      token: null,
      setAuth: (player) =>
        set({
          player,
          playerId: player.id,
          roomId: player.roomId,
          token: player.token,
        }),
      clearAuth: () =>
        set({
          player: null,
          playerId: null,
          roomId: null,
          token: null,
        }),
      updatePlayer: (updates) =>
        set((state) => ({
          player: state.player ? { ...state.player, ...updates } : null,
        })),
    }),
    {
      name: 'kobayakawa-auth',
      partialize: (state) => ({
        player: state.player,
        playerId: state.playerId,
        roomId: state.roomId,
        token: state.token,
      }),
    }
  )
);