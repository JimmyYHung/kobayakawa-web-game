import { useCallback } from 'react';
import { useGameStore } from '../state/gameStore';
import { useAuthStore } from '../state/authStore';
import { shouldLogWebSocketEvents } from '../config/debug';

type ServerMessage =
  | { type: 'state_updated'; visible_state: any }
  | { type: 'room_updated'; room: any }
  | { type: 'player_joined'; player: any }
  | { type: 'player_left'; player_id: string; new_host: string | null }
  | { type: 'host_changed'; new_host_id: string }
  | { type: 'player_ready'; player_id: string; ready: boolean }
  | { type: 'game_started'; game_id: string }
  | { type: 'phase_changed'; phase: string; round: number }
  | { type: 'turn_changed'; current_actor: string | null; player_id: string | null }
  | { type: 'card_drawn'; player_id: string; card: number | null; visible_to: string }
  | { type: 'card_discarded'; player_id: string; discarded_card: number; kept_card: number }
  | { type: 'kobayakawa_replaced'; old_kobayakawa: number | null; new_kobayakawa: number }
  | { type: 'bet_submitted'; player_id: string; decision: 'fight' | 'pass' }
  | { type: 'all_bets_submitted' }
  | { type: 'cards_revealed'; revealed: any[]; winner: string | null; winner_seat: number | null; pot_awarded: number }
  | { type: 'round_resolved'; winner: string | null; details: any }
  | { type: 'game_finished'; winner: string | null; final_scores: any[] }
  | { type: 'error'; code: string; message: string; request_id: string | null }
  | { type: 'pong' };

type ClientMessage =
  | { type: 'join_room'; room_code: string; player_name: string }
  | { type: 'leave_room' }
  | { type: 'set_ready'; ready: boolean }
  | { type: 'start_game' }
  | { type: 'action'; request_id: string; action: any }
  | { type: 'bet'; request_id: string; decision: 'fight' | 'pass' }
  | { type: 'request_state' }
  | { type: 'request_events' }
  | { type: 'ping' };

class WebSocketClient {
  private ws: WebSocket | null = null;
  private roomId: string | null = null;
  private playerId: string | null = null;
  private token: string | null = null;
  private reconnectAttempts = 0;
  private maxReconnectAttempts = 5;
  private reconnectDelay = 1000;
  private messageQueue: ClientMessage[] = [];
  private isConnecting = false;
  private listeners: Map<string, Set<(msg: ServerMessage) => void>> = new Map();

  connect(roomId: string, playerId: string, token: string) {
    // Already connected: keep the existing socket instead of opening a second one.
    if (this.ws?.readyState === WebSocket.OPEN) return;

    this.roomId = roomId;
    this.playerId = playerId;
    this.token = token;
    this.isConnecting = true;

    const wsUrl = `${window.location.protocol === 'https:' ? 'wss:' : 'ws:'}//${window.location.host}/ws/rooms/${roomId}?player_id=${playerId}&token=${token}`;

    try {
      this.ws = new WebSocket(wsUrl);
      this.setupEventHandlers();
    } catch (error) {
      console.error('Failed to create WebSocket:', error);
      this.scheduleReconnect();
    }
  }

  private setupEventHandlers() {
    if (!this.ws) return;

    this.ws.onopen = () => {
      if (shouldLogWebSocketEvents()) {
        console.log('WebSocket connected');
      }
      this.isConnecting = false;
      this.reconnectAttempts = 0;
      this.flushMessageQueue();
    };

    this.ws.onmessage = (event) => {
      try {
        const message: ServerMessage = JSON.parse(event.data);
        this.handleMessage(message);
      } catch (error) {
        console.error('Failed to parse WebSocket message:', error);
      }
    };

    this.ws.onclose = () => {
      if (shouldLogWebSocketEvents()) {
        console.log('WebSocket disconnected');
      }
      this.isConnecting = false;
      // If ws is already null, this was a manual disconnect; don't reconnect.
      if (this.ws !== null) {
        this.scheduleReconnect();
      }
    };

    this.ws.onerror = (error) => {
      console.error('WebSocket error:', error);
    };
  }

  private handleMessage(message: ServerMessage) {
    if (shouldLogWebSocketEvents()) {
      console.log('[WebSocket] Received message:', message.type, message);
    }
    
    // Notify listeners first (for custom handling in components)
    const listeners = this.listeners.get(message.type);
    if (listeners) {
      if (shouldLogWebSocketEvents()) {
        console.log(`[WebSocket] Notifying ${listeners.size} listeners for ${message.type}`);
      }
      listeners.forEach((callback) => callback(message));
    } else {
      if (shouldLogWebSocketEvents()) {
        console.log(`[WebSocket] No listeners for ${message.type}`);
      }
    }

    // Also notify wildcard listeners
    const allListeners = this.listeners.get('*');
    if (allListeners) {
      allListeners.forEach((callback) => callback(message));
    }

    // Update game store for specific message types
    // (only for messages that don't need custom transformation)
    const gameStore = useGameStore.getState();
    
    switch (message.type) {
      case 'card_drawn':
        if (message.visible_to === this.playerId && message.card !== null) {
          gameStore.setPendingDraw(message.card);
        }
        break;
      case 'card_discarded':
        gameStore.setPendingDraw(null);
        break;
      case 'round_resolved':
      case 'game_finished':
        gameStore.setPendingDraw(null);
        break;
      // Note: state_updated, phase_changed, turn_changed are handled by component subscriptions
    }
  }

  private scheduleReconnect() {
    if (this.reconnectAttempts >= this.maxReconnectAttempts) {
      console.error('Max reconnect attempts reached');
      return;
    }

    if (this.isConnecting) return;

    const delay = this.reconnectDelay * Math.pow(2, this.reconnectAttempts);
    this.reconnectAttempts++;
    
    if (shouldLogWebSocketEvents()) {
      console.log(`Reconnecting in ${delay}ms (attempt ${this.reconnectAttempts})`);
    }
    
    setTimeout(() => {
      if (this.roomId && this.playerId && this.token) {
        this.connect(this.roomId, this.playerId, this.token);
      }
    }, delay);
  }

  private flushMessageQueue() {
    while (this.messageQueue.length > 0) {
      const msg = this.messageQueue.shift();
      if (msg) this.send(msg);
    }
  }

  send(message: ClientMessage) {
    if (this.ws?.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify(message));
    } else {
      this.messageQueue.push(message);
    }
  }

  disconnect() {
    this.messageQueue = [];
    this.reconnectAttempts = this.maxReconnectAttempts;
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
  }

  on<T extends ServerMessage['type']>(type: T, callback: (msg: Extract<ServerMessage, { type: T }>) => void) {
    if (!this.listeners.has(type)) {
      this.listeners.set(type, new Set());
    }
    this.listeners.get(type)!.add(callback as (msg: ServerMessage) => void);

    return () => {
      this.listeners.get(type)?.delete(callback as (msg: ServerMessage) => void);
    };
  }

  onAny(callback: (msg: ServerMessage) => void) {
    if (!this.listeners.has('*')) {
      this.listeners.set('*', new Set());
    }
    this.listeners.get('*')!.add(callback);

    return () => {
      this.listeners.get('*')?.delete(callback);
    };
  }

  isConnected() {
    return this.ws?.readyState === WebSocket.OPEN;
  }
}

// Singleton instance
export const wsClient = new WebSocketClient();

export function useWebSocket() {
  const { roomId, playerId, token } = useAuthStore();

  // This hook just provides access to the singleton
  // Actual connection is managed by the pages
  const connect = useCallback(() => {
    if (roomId && playerId && token) {
      wsClient.connect(roomId, playerId, token);
    }
  }, [roomId, playerId, token]);

  const disconnect = useCallback(() => {
    wsClient.disconnect();
  }, []);

  return {
    connect,
    disconnect,
    send: (msg: ClientMessage) => wsClient.send(msg),
    on: wsClient.on.bind(wsClient),
    onAny: wsClient.onAny.bind(wsClient),
    isConnected: () => wsClient.isConnected(),
  };
}
