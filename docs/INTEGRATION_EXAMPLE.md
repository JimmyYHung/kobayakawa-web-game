# Debug Configuration - Integration Examples

This document shows practical examples of integrating the debug configuration system into your code.

## Backend Integration Examples

### 1. HTTP Request Logging (Middleware)

```rust
// src/middleware/logging.rs

use axum::{
    body::Body,
    extract::State,
    http::Request,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use crate::config::AppConfig;

pub async fn log_requests(
    State(config): State<Arc<AppConfig>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    if config.debug.enabled && config.debug.log_requests {
        let method = request.method().clone();
        let uri = request.uri().clone();
        let start = std::time::Instant::now();
        
        tracing::debug!(
            target: "http::request",
            method = %method,
            uri = %uri,
            "Incoming request"
        );
        
        let response = next.run(request).await;
        let duration = start.elapsed();
        
        tracing::debug!(
            target: "http::response",
            method = %method,
            uri = %uri,
            status = response.status().as_u16(),
            duration_ms = duration.as_millis(),
            "Request completed"
        );
        
        response
    } else {
        next.run(request).await
    }
}
```

### 2. Database Query Logging

```rust
// src/repositories/room_repository.rs

use sqlx::{SqlitePool, Row};
use crate::config::AppConfig;

impl RoomRepository {
    pub async fn find_by_id(
        &self,
        room_id: &str,
        config: &AppConfig,
    ) -> Result<Option<Room>, sqlx::Error> {
        let query = "SELECT * FROM rooms WHERE id = ?";
        
        if config.debug.enabled && config.debug.log_database_queries {
            tracing::debug!(
                target: "db::query",
                query = query,
                room_id = room_id,
                "Executing query"
            );
        }
        
        let start = std::time::Instant::now();
        let result = sqlx::query(query)
            .bind(room_id)
            .fetch_optional(&self.pool)
            .await;
        
        if config.debug.enabled && config.debug.log_database_queries {
            let duration = start.elapsed();
            tracing::debug!(
                target: "db::result",
                query = query,
                duration_us = duration.as_micros(),
                found = result.as_ref().map(|r| r.is_some()).unwrap_or(false),
                "Query completed"
            );
        }
        
        result.map(|row_opt| row_opt.map(|row| /* parse row */))
    }
}
```

### 3. WebSocket Message Logging

```rust
// src/ws/hub.rs

use crate::ws::message::ServerMessage;
use crate::config::AppConfig;

impl WebSocketHub {
    pub async fn broadcast(
        &self,
        room_id: &str,
        message: ServerMessage,
        config: &AppConfig,
    ) -> Result<(), HubError> {
        if config.debug.enabled && config.debug.log_websocket_messages {
            tracing::debug!(
                target: "ws::broadcast",
                room_id = room_id,
                message_type = message.message_type(),
                payload_size = message.payload_size(),
                "Broadcasting message"
            );
        }
        
        // Actual broadcast logic
        self.send_to_room(room_id, message).await?;
        
        if config.debug.enabled && config.debug.log_websocket_messages {
            tracing::debug!(
                target: "ws::broadcast",
                room_id = room_id,
                "Broadcast completed"
            );
        }
        
        Ok(())
    }
}
```

### 4. Conditional Debug Endpoints

```rust
// src/routes/debug.rs

use axum::{
    extract::State,
    routing::get,
    Json,
    Router,
};
use std::sync::Arc;
use crate::config::AppConfig;

pub fn debug_routes(config: Arc<AppConfig>) -> Router {
    // Only register debug endpoints if debug is enabled
    if config.debug.enabled {
        Router::new()
            .route("/debug/config", get(get_config))
            .route("/debug/metrics", get(get_metrics))
            .route("/debug/health", get(get_detailed_health))
            .with_state(config)
    } else {
        Router::new() // Empty router
    }
}

async fn get_config(
    State(config): State<Arc<AppConfig>>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "debug": {
            "enabled": config.debug.enabled,
            "log_level": config.debug.log_level,
            "log_requests": config.debug.log_requests,
        },
        "server": {
            "host": config.server.host,
            "port": config.server.port,
        }
    }))
}
```

## Frontend Integration Examples

### 1. API Client with Debug Logging

```typescript
// src/api/client.ts

import { debug, shouldLogApiCalls } from '@/config/debug';

export class ApiClient {
  private baseUrl: string;

  constructor(baseUrl: string) {
    this.baseUrl = baseUrl;
  }

  async request<T>(
    endpoint: string,
    options?: RequestInit
  ): Promise<T> {
    const url = `${this.baseUrl}${endpoint}`;
    
    if (shouldLogApiCalls()) {
      debug.api('→', options?.method || 'GET', endpoint, options?.body);
    }

    const start = performance.now();
    
    try {
      const response = await fetch(url, options);
      const data = await response.json();
      
      if (shouldLogApiCalls()) {
        const duration = performance.now() - start;
        debug.api(
          '←',
          response.status,
          endpoint,
          `${duration.toFixed(2)}ms`,
          data
        );
      }
      
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${data.message}`);
      }
      
      return data;
    } catch (error) {
      if (shouldLogApiCalls()) {
        debug.api('✗', endpoint, 'failed:', error);
      }
      throw error;
    }
  }
}
```

### 2. Zustand Store with State Logging

```typescript
// src/stores/gameStore.ts

import { create } from 'zustand';
import { debug, shouldLogStateChanges } from '@/config/debug';

interface GameState {
  gameId: string | null;
  players: Player[];
  currentPhase: GamePhase;
  
  setGameId: (id: string) => void;
  addPlayer: (player: Player) => void;
  setPhase: (phase: GamePhase) => void;
}

export const useGameStore = create<GameState>((set) => ({
  gameId: null,
  players: [],
  currentPhase: 'lobby',
  
  setGameId: (id) => {
    if (shouldLogStateChanges()) {
      debug.state('setGameId:', id);
    }
    set({ gameId: id });
  },
  
  addPlayer: (player) => {
    if (shouldLogStateChanges()) {
      debug.state('addPlayer:', player);
    }
    set((state) => ({ 
      players: [...state.players, player] 
    }));
  },
  
  setPhase: (phase) => {
    if (shouldLogStateChanges()) {
      debug.state('Phase transition:', phase);
    }
    set({ currentPhase: phase });
  },
}));

// Optional: Add middleware for automatic logging
const loggerMiddleware = (config) => (set, get, api) => {
  return config(
    (...args) => {
      if (shouldLogStateChanges()) {
        debug.state('State before:', get());
      }
      set(...args);
      if (shouldLogStateChanges()) {
        debug.state('State after:', get());
      }
    },
    get,
    api
  );
};
```

### 3. WebSocket Client with Event Logging

```typescript
// src/ws/client.ts

import { io, Socket } from 'socket.io-client';
import { debug, shouldLogWebSocketEvents } from '@/config/debug';

export class WebSocketClient {
  private socket: Socket | null = null;

  connect(url: string, roomId: string) {
    if (shouldLogWebSocketEvents()) {
      debug.ws('Connecting to', url, 'room:', roomId);
    }

    this.socket = io(url, {
      query: { roomId },
    });

    this.socket.on('connect', () => {
      if (shouldLogWebSocketEvents()) {
        debug.ws('✓ Connected, ID:', this.socket?.id);
      }
    });

    this.socket.on('disconnect', (reason) => {
      if (shouldLogWebSocketEvents()) {
        debug.ws('✗ Disconnected:', reason);
      }
    });

    this.socket.on('error', (error) => {
      if (shouldLogWebSocketEvents()) {
        debug.ws('✗ Error:', error);
      }
    });

    // Log all incoming messages
    this.socket.onAny((event, ...args) => {
      if (shouldLogWebSocketEvents()) {
        debug.ws('← Received:', event, args);
      }
    });
  }

  emit(event: string, data: any) {
    if (shouldLogWebSocketEvents()) {
      debug.ws('→ Sending:', event, data);
    }
    this.socket?.emit(event, data);
  }

  disconnect() {
    if (shouldLogWebSocketEvents()) {
      debug.ws('Disconnecting...');
    }
    this.socket?.disconnect();
  }
}
```

### 4. React Component with Dev Tools

```typescript
// src/components/DebugPanel.tsx

import React from 'react';
import { shouldShowDevTools, getDebugConfig } from '@/config/debug';
import { useGameStore } from '@/stores/gameStore';

export const DebugPanel: React.FC = () => {
  const gameState = useGameStore();
  const debugConfig = getDebugConfig();

  // Only render if debug mode is enabled
  if (!shouldShowDevTools()) {
    return null;
  }

  return (
    <div className="fixed bottom-4 right-4 bg-black/90 text-white p-4 rounded-lg max-w-md">
      <h3 className="font-bold mb-2">🐛 Debug Panel</h3>
      
      <div className="space-y-2 text-xs">
        <div>
          <strong>Config:</strong>
          <pre className="mt-1 overflow-auto">
            {JSON.stringify(debugConfig, null, 2)}
          </pre>
        </div>
        
        <div>
          <strong>Game State:</strong>
          <pre className="mt-1 overflow-auto">
            {JSON.stringify(gameState, null, 2)}
          </pre>
        </div>
        
        <div>
          <strong>Performance:</strong>
          <div>Memory: {(performance.memory?.usedJSHeapSize / 1048576).toFixed(2)} MB</div>
        </div>
      </div>
    </div>
  );
};
```

### 5. App Initialization

```typescript
// src/App.tsx

import { useEffect } from 'react';
import { loadDebugConfig } from '@/config/debug';
import { DebugPanel } from '@/components/DebugPanel';

function App() {
  useEffect(() => {
    // Load debug configuration on app start
    loadDebugConfig().then((config) => {
      console.log('Debug configuration loaded:', config);
    });
  }, []);

  return (
    <div className="App">
      {/* Your app components */}
      <DebugPanel />
    </div>
  );
}

export default App;
```

## Environment-Specific Configuration

### Development Environment

```bash
# .env.development
APP_DEBUG__ENABLED=true
APP_DEBUG__LOG_LEVEL=debug
APP_DEBUG__LOG_REQUESTS=true
APP_DEBUG__LOG_DATABASE_QUERIES=true
APP_DEBUG__LOG_WEBSOCKET_MESSAGES=true
```

```json
// frontend/public/debug.config.json (development)
{
  "enabled": true,
  "log_api_calls": true,
  "log_state_changes": true,
  "log_websocket_events": true,
  "show_dev_tools": true
}
```

### Production Environment

```bash
# .env.production
APP_DEBUG__ENABLED=false
```

```json
// frontend/public/debug.config.json (production)
{
  "enabled": false,
  "log_api_calls": false,
  "log_state_changes": false,
  "log_websocket_events": false,
  "show_dev_tools": false
}
```

## Testing with Debug Configuration

```rust
// tests/with_debug.rs

#[tokio::test]
async fn test_with_debug_enabled() {
    std::env::set_var("APP_DEBUG__ENABLED", "true");
    std::env::set_var("APP_DEBUG__LOG_REQUESTS", "true");
    
    let config = AppConfig::load().unwrap();
    assert!(config.debug.enabled);
    assert!(config.debug.log_requests);
    
    // Your test logic here
}
```

## Tips

1. **Structured Logging**: Use structured logging (tracing crate) with targets
2. **Performance**: Check debug flag before expensive operations
3. **Security**: Never log sensitive data even in debug mode
4. **Granularity**: Use specific debug flags instead of enabling everything
5. **Testing**: Test both with debug on and off

## See Also

- [DEBUG_CONFIG.md](DEBUG_CONFIG.md) - Full configuration reference
- [examples/debug_usage.rs](examples/debug_usage.rs) - Runnable example
