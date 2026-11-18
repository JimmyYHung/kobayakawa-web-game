import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { useAuthStore } from './authStore';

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
}

export interface GameState {
  gameId: string;
  roomId: string;
  phase: 'lobby' | 'setup' | 'action' | 'betting' | 'reveal' | 'resolution' | 'roundEnd' | 'finished';
  round: number;
  deckCount: number;
  discardPile: number[];
  kobayakawa: number | null;
  pot: number;
  roundBets: number;
  currentActor: string | null;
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
  events: GameEvent[];
  setGame: (game: GameState) => void;
  updateGame: (updates: Partial<GameState>) => void;
  setPendingDraw: (card: number | null) => void;
  addEvent: (event: GameEvent) => void;
  clearEvents: () => void;
  clearGame: () => void;
}

export interface GameEvent {
  type: string;
  payload: unknown;
  timestamp: number;
}

export const useGameStore = create<GameStoreState>()(
  subscribeWithSelector((set) => ({
    game: null,
    pendingDrawCard: null,
    events: [],
    setGame: (game) => set({ game, pendingDrawCard: null }),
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