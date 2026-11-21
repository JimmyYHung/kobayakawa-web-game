const API_BASE = '/api';

export interface ApiResponse<T> {
  ok: boolean;
  data?: T;
  error?: {
    code: string;
    message: string;
    details?: unknown;
  };
}

async function request<T>(
  path: string,
  options: RequestInit = {}
): Promise<T> {
  const response = await fetch(`${API_BASE}${path}`, {
    headers: {
      'Content-Type': 'application/json',
      ...options.headers,
    },
    ...options,
  });

  const data: any = await response.json();

  if (typeof data.ok === 'boolean') {
    if (!data.ok) {
      throw new ApiError(data.error?.code || 'UNKNOWN_ERROR', data.error?.message || 'Unknown error');
    }
    return data.data as T;
  }

  // Backend returns raw payload without envelope
  return data as T;
}

export class ApiError extends Error {
  constructor(public code: string, message: string) {
    super(message);
    this.name = 'ApiError';
  }
}

// Room APIs
export interface CreateRoomRequest {
  host_name: string;
  max_players?: number;
}

export interface CreateRoomResponse {
  room: RoomResponse;
  player_id: string;
  token: string;
}

export interface JoinRoomRequest {
  player_name: string;
}

export interface JoinRoomResponse {
  room: RoomResponse;
  player_id: string;
  seat: number;
  token: string;
}

export interface RoomResponse {
  id: string;
  code: string;
  host_player_id: string | null;
  status: 'waiting' | 'in_progress' | 'finished';
  max_players: number;
  settings: RoomSettings;
  created_at: string;
  updated_at: string;
  player_count: number;
}

export interface RoomSettings {
  keep_starting_player_on_no_bet: boolean;
  final_tiebreaker: 'host' | 'shared';
  adjust_pot_at_round_7: boolean;
}

export interface SetReadyRequest {
  ready: boolean;
}

export interface UpdateSettingsRequest {
  settings: RoomSettings;
}

export const roomApi = {
  create: (data: CreateRoomRequest) =>
    request<CreateRoomResponse>('/rooms', {
      method: 'POST',
      body: JSON.stringify(data),
    }),

  get: (roomId: string) =>
    request<RoomResponse>(`/rooms/${roomId}`),

  getByCode: (code: string) =>
    request<RoomResponse>(`/rooms/code/${code}`),

  join: (roomId: string, data: JoinRoomRequest) =>
    request<JoinRoomResponse>(`/rooms/${roomId}/join`, {
      method: 'POST',
      body: JSON.stringify(data),
    }),

  joinByCode: (code: string, data: JoinRoomRequest) =>
    request<JoinRoomResponse>(`/rooms/code/${code}/join`, {
      method: 'POST',
      body: JSON.stringify(data),
    }),

  leave: (roomId: string, playerId: string) =>
    request<{ new_host: string | null }>(`/rooms/${roomId}/leave`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
    }),

  setReady: (roomId: string, playerId: string, ready: boolean) =>
    request<{ ok: boolean }>(`/rooms/${roomId}/ready`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
      body: JSON.stringify({ ready }),
    }),

  start: (roomId: string, playerId: string) =>
    request<{ game_id: string }>(`/rooms/${roomId}/start`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
    }),

  updateSettings: (roomId: string, playerId: string, settings: RoomSettings) =>
    request<RoomResponse>(`/rooms/${roomId}/settings`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
      body: JSON.stringify({ settings }),
    }),
};

// Game APIs
export interface ActionRequest {
  request_id: string;
  action: GameAction;
}

export interface BetRequest {
  request_id: string;
  decision: 'fight' | 'pass';
}

export type GameAction =
  | { type: 'draw_and_discard'; keep: null }
  | { type: 'draw_and_discard'; keep: 'hand' | 'drawn' }
  | { type: 'replace_kobayakawa' };

export interface GameStateResponse {
  game_id: string;
  room_id: string;
  phase: 'lobby' | 'setup' | 'action' | 'betting' | 'reveal' | 'resolution' | 'round_end' | 'finished';
  round: number;
  deck_count: number;
  discard_pile: number[];
  kobayakawa: number | null;
  pot: number;
  round_bets: number;
  current_actor: string | null;
  starting_player: string | null;
  winner: string | null;
  final_winner: string | null;
  players: PlayerStateResponse[];
  is_my_turn: boolean;
  can_bet: boolean;
  bet_cost: number;
}

export interface PlayerStateResponse {
  id: string;
  seat: number;
  name: string;
  connected: boolean;
  coins: number;
  hand: number | null;
  pending_draw: number | null;
  discarded: number[];
  has_acted: boolean;
  bet: 'fight' | 'pass' | null;
  rounds_won: number;
  is_ready: boolean;
}

export interface GameEvent {
  id: string;
  game_id: string;
  round: number;
  phase: string;
  event_type: string;
  payload: unknown;
  created_at: string;
}

export const gameApi = {
  action: (gameId: string, playerId: string, data: ActionRequest) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/action`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
      body: JSON.stringify(data),
    }),

  bet: (gameId: string, playerId: string, data: BetRequest) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/bet`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
      body: JSON.stringify(data),
    }),

  resolve: (gameId: string) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/resolve`, {
      method: 'POST',
    }),

  getState: (gameId: string, playerId: string) =>
    request<GameStateResponse>(`/games/${gameId}/state`, {
      headers: {
        'X-Player-Id': playerId,
      },
    }),

  getEvents: (gameId: string, playerId: string) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/events`, {
      headers: {
        'X-Player-Id': playerId,
      },
    }),

  actionTimeout: (gameId: string, playerId: string) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/action/timeout`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
    }),

  betTimeout: (gameId: string, playerId: string) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/bet/timeout`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
    }),
};