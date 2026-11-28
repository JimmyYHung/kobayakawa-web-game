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
  const { headers: optionHeaders, ...restOptions } = options;
  const response = await fetch(`${API_BASE}${path}`, {
    ...restOptions,
    headers: {
      'Content-Type': 'application/json',
      ...optionHeaders,
    },
  });

  // Guard against empty / non-JSON bodies (e.g. 404 or extractor failures)
  let data: unknown = null;
  try {
    data = await response.json();
  } catch {
    // Empty or non-JSON body; leave data as null
  }

  if (typeof data === 'object' && data !== null && 'ok' in data) {
    const envelope = data as { ok: unknown; data?: T; error?: unknown };
    if (envelope.ok === true) {
      return envelope.data as T;
    }
    if (envelope.ok === false) {
      const err = envelope.error as { code: string; message: string; details?: unknown } | undefined;
      throw new ApiError(err?.code || 'UNKNOWN_ERROR', err?.message || 'Unknown error', err?.details);
    }
  }

  if (!response.ok) {
    throw new ApiError('HTTP_ERROR', `HTTP ${response.status}`, undefined);
  }

  // Backend returns raw payload without envelope
  return data as T;
}

export class ApiError extends Error {
  constructor(
    public code: string,
    message: string,
    public details?: unknown
  ) {
    super(message);
    this.name = 'ApiError';
  }
}

// Room APIs
export interface CreateRoomRequest {
  host_name: string;
  max_players: number;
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

export interface JoinAiRequest {
  strategy?: number;
}

export interface JoinAiResponse {
  room: RoomResponse;
  player_id: string;
  seat: number;
}

export interface RoomResponse {
  id: string;
  code: string;
  host_player_id: string | null;
  status: string;
  max_players: number;
  settings: RoomSettings;
  created_at: string;
  updated_at: string;
  player_count: number;
  players: { id: string; seat: number; name: string; controller: string; is_ready: boolean }[];
}

export interface RoomSettings {
  keep_starting_player_on_no_bet?: boolean;
  final_tiebreaker?: 'host' | 'shared';
  adjust_pot_at_round_7?: boolean;
}

export interface SetReadyRequest {
  ready: boolean;
}

export interface UpdateSettingsRequest {
  settings: RoomSettings;
}

export const roomApi = {
  create: (req: CreateRoomRequest) =>
    request<CreateRoomResponse>('/rooms', {
      method: 'POST',
      body: JSON.stringify(req),
    }),

  get: (roomId: string) =>
    request<RoomResponse>(`/rooms/${roomId}`),

  getByCode: (code: string) =>
    request<RoomResponse>(`/rooms/code/${code}`),

  join: (roomId: string, playerName: string) =>
    request<JoinRoomResponse>(`/rooms/${roomId}/join`, {
      method: 'POST',
      body: JSON.stringify({ player_name: playerName }),
    }),

  joinByCode: (roomCode: string, playerName: string) =>
    request<JoinRoomResponse>(`/rooms/code/${roomCode}/join`, {
      method: 'POST',
      body: JSON.stringify({ player_name: playerName }),
    }),

  joinAi: (roomCode: string, strategy?: number) =>
    request<JoinAiResponse>(`/rooms/code/${roomCode}/join-ai`, {
      method: 'POST',
      body: JSON.stringify({ strategy }),
    }),

  leave: (roomId: string, playerId: string) =>
    request<void>(`/rooms/${roomId}/leave`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
    }),

  setReady: (roomId: string, playerId: string, ready: boolean) =>
    request<void>(`/rooms/${roomId}/ready`, {
      method: 'POST',
      headers: {
        'X-Player-Id': playerId,
      },
      body: JSON.stringify({ ready }),
    }),

  startGame: (roomId: string, hostId: string) =>
    request<{ game_id: string }>(`/rooms/${roomId}/start`, {
      method: 'POST',
      headers: {
        'X-Player-Id': hostId,
      },
    }),

  updateSettings: (roomId: string, playerId: string, settings: RoomSettings) =>
    request<void>(`/rooms/${roomId}/settings`, {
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
  decision: BetDecision;
}

export interface ControllerRequest {
  player_id: string;
  controller: 'human' | 'ai';
}

export type BetDecision = 'fight' | 'pass';

export type GameAction =
  | { type: 'draw_and_discard'; keep: null }
  | { type: 'draw_and_discard'; keep: 'hand' | 'drawn' }
  | { type: 'replace_kobayakawa' };

export interface GameStateResponse {
  game_id: string;
  room_id: string;
  room_code: string;
  phase: string;
  flow_state: string;
  round: number;
  deck_count: number;
  discard_pile: number[];
  kobayakawa: number | null;
  pot: number;
  round_bets: number;
  current_actor: string | null;
  current_bettor: string | null;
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
  controller: 'human' | 'ai';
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
  action: (gameId: string, playerId: string, data: ActionRequest, signal?: AbortSignal) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/action`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'X-Player-Id': playerId,
      },
      body: JSON.stringify(data),
      signal,
    }),

  bet: (gameId: string, playerId: string, data: BetRequest, signal?: AbortSignal) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/bet`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'X-Player-Id': playerId,
      },
      body: JSON.stringify(data),
      signal,
    }),

  setPlayerController: (gameId: string, playerId: string, controller: 'human' | 'ai') =>
    request<{ ok: boolean; data: { player_id: string; controller: string } }>(
      `/games/${gameId}/controller`,
      {
        method: 'POST',
        headers: {
          'X-Player-Id': playerId,
        },
        body: JSON.stringify({ player_id: playerId, controller }),
      }
    ),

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

  continueRound: (gameId: string) =>
    request<{ events: GameEvent[] }>(`/games/${gameId}/continue`, {
      method: 'POST',
    }),
};
