# API / 元件

本頁說明 Kobayakawa Web 的 HTTP REST 端點、WebSocket 訊息、請求／回應規格與錯誤處理慣例。所有端點定義於 `backend/src/games/kobayakawa/routes/`，路由註冊於 `backend/src/main.rs`。

## HTTP 端點總表

| 方法 | 路徑 | 用途 | 狀態 |
|---|---|---|---|
| GET | `/healthz` | 存活檢查，回傳 `{"status":"ok","service":"kobayakawa-web","version":...}` | 實作 |
| GET | `/readyz` | 就緒檢查，回傳 `{"status":"ready"}` | 實作 |
| POST | `/api/rooms` | 建立房間 | 實作 |
| GET | `/api/rooms/:room_id` | 取得房間詳情 | 實作 |
| GET | `/api/rooms/code/:code` | 透過邀請碼取得房間 | 實作 |
| POST | `/api/rooms/:room_id/join` | 加入房間 | 實作 |
| POST | `/api/rooms/code/:code/join` | 透過邀請碼加入房間 | 實作 |
| POST | `/api/rooms/code/:code/join-ai` | 透過邀請碼加入 AI 玩家 | 實作 |
| POST | `/api/rooms/:room_id/leave` | 離開房間 | 實作 |
| POST | `/api/rooms/:room_id/ready` | 設定準備狀態 | 實作 |
| POST | `/api/rooms/:room_id/start` | 開始遊戲 | 實作 |
| POST | `/api/rooms/:room_id/settings` | 更新房間設定 | 實作 |
| POST | `/api/games/:game_id/action` | 提交遊戲動作（DrawAndDiscard / ReplaceKobayakawa） | 實作 |
| POST | `/api/games/:game_id/bet` | 提交下注（Fight / Pass） | 實作 |
| POST | `/api/games/:game_id/resolve` | 結算當輪 | 實作 |
| POST | `/api/games/:game_id/continue` | 進入下一輪／繼續遊戲 | 實作 |
| GET | `/api/games/:game_id/state` | 取得遊戲狀態（依玩家過濾私牌） | 實作 |
| GET | `/api/games/:game_id/events` | 取得遊戲事件歷史 | 實作 |
| POST | `/api/games/:game_id/action/timeout` | 處理動作逾時 | 實作 |
| POST | `/api/games/:game_id/bet/timeout` | 處理下注逾時 | 實作 |
| POST | `/api/games/:game_id/controller` | 設定玩家控制器（人類 / AI） | 實作 |
| GET | `/ws/rooms/:room_id` | WebSocket 即時狀態同步 | 實作 |

**來源**：`backend/src/games/kobayakawa/routes/rooms.rs`、`games.rs`、`ws.rs`、`backend/src/core/health.rs`；路由註冊於 `backend/src/main.rs`（`room_router`、`game_router`、`ws_router`）。

> **注意**：`get_game_events`（`GET /api/games/:game_id/events`）已於 handler 實作，但目前未在 `main.rs` 註冊路由；需要時於 `game_router` 補上 `.route("/api/games/:game_id/events", get(games::get_game_events))`。

## 錯誤處理慣例

所有服務錯誤統一轉換為 `ApiError`，對應 HTTP 狀態碼（`backend/src/core/error.rs`）：

| ApiError 變體 | HTTP 狀態碼 | 說明 |
|---|---|---|
| `NotFound` | 404 | 房間／遊戲／玩家不存在 |
| `RoomFull` | 400 | 房間已滿 |
| `PlayerNotInRoom` | 400 | 玩家不在該房間 |
| `NotYourTurn` | 400 | 非該玩家行動順序 |
| `InvalidPhase` | 400 | 當前階段不允許該操作 |
| `InvalidAction` | 400 | 無效動作 |
| `InsufficientCoins` | 400 | 錢幣不足 |
| `PlayerAlreadyInRoom` | 400 | 玩家已在房間內 |
| `NotHost` | 403 | 非房主 |
| `GameInProgress` | 400 | 遊戲已進行中 |
| `InvalidPlayerCount` | 400 | 玩家數不符合 3–6 人 |
| `Validation` | 400 | 輸入驗證失敗 |
| `Unauthorized` | 401 | 未授權 |
| `RateLimited` | 429 | 觸發速率限制 |
| `DuplicateRequest` | 409 | 重複請求 |
| `Internal` | 500 | 伺服器內部錯誤 |

**來源**：`backend/src/core/error.rs`（`ApiError` 列舉與 `IntoResponse` 實作；`routes::error` 由 core 重新匯出）。

## 調用關係圖

這張圖回答：HTTP / WebSocket 請求進入後，經過哪些層級與模組才能完成一個業務操作？

```mermaid
flowchart TD
    Client["客戶端<br/>React + socket.io-client"]
    subgraph Entry["進入層"]
        Router[Axum Router<br/>backend/src/main.rs]
        Middleware[Middleware<br/>Trace / CORS / Request-ID]
    end
    subgraph Controller["控制層（Route Handler）"]
        Rooms[rooms::*<br/>routes/rooms.rs]
        Games[games::*<br/>routes/games.rs]
        WS[ws_handler<br/>routes/ws.rs]
    end
    subgraph Service["服務層"]
        RoomSvc[RoomService<br/>services/room_service.rs]
        GameSvc[GameService<br/>services/game_service.rs]
        Persist[PersistenceService<br/>services/persistence.rs]
    end
    subgraph Repository["儲存層"]
        RoomRepo[RoomRepository<br/>repositories/room_repository.rs]
        GameRepo[GameRepository<br/>repositories/game_repository.rs]
    end
    subgraph DB["資料庫"]
        SQLite[(SQLite<br/>kobayakawa.db)]
    end
    subgraph WS["即時推播"]
        Hub[WsHub<br/>core/ws/hub.rs]
    end

    Client --> Router
    Router --> Middleware
    Middleware --> Rooms & Games & WS
    Rooms --> RoomSvc
    Games --> GameSvc
    WS --> Hub
    RoomSvc --> RoomRepo
    GameSvc --> GameRepo
    RoomSvc --> Persist
    GameSvc --> Persist
    RoomRepo --> SQLite
    GameRepo --> SQLite
    Hub -->|ServerMessage 廣播| Client
```

**讀圖重點**：進入層負責路由與跨剖面關注（請求 ID、CORS、追蹤）；控制層只做請求反序列化與呼叫 Service；Service 決定業務規則、呼叫 Repository 與 Persistence，並經由 `WsHub` 推播 `ServerMessage` 給客戶端。資料庫存取不直接從控制層觸達，必須經 Repository。

## WebSocket 訊息規格

客戶端 → 伺服器（`ClientMessage`，`backend/src/core/ws/message.rs`）：

| 訊息類型 | 用途 |
|---|---|
| `join_room` | 加入房間 |
| `leave_room` | 離開房間 |
| `set_ready` | 設定準備 |
| `start_game` | 開始遊戲 |
| `update_settings` | 更新房間設定 |
| `action` | 提交遊戲動作 |
| `bet` | 提交下注 |
| `request_state` | 請求目前遊戲狀態 |
| `request_events` | 請求遊戲事件 |
| `ping` | 心跳 |

伺服器 → 客戶端（`ServerMessage`，`backend/src/core/ws/message.rs`）：

| 訊息類型 | 用途 |
|---|---|
| `state_updated` | 遊戲狀態更新 |
| `room_updated` | 房間資訊更新 |
| `player_joined` / `player_left` | 玩家加入／離開 |
| `host_changed` | 房主變更 |
| `player_ready` | 玩家準備狀態變更 |
| `game_started` | 遊戲開始 |
| `phase_changed` | 階段轉換 |
| `turn_changed` | 行動順序變更 |
| `card_drawn` / `card_discarded` | 抽牌／棄牌 |
| `bet_submitted` | 下注提交 |
| `round_resolved` | 輪結算 |
| `game_finished` | 遊戲結束 |
| `error` | 錯誤通知 |

**事件常數**：`backend/src/games/kobayakawa/domain/event.rs` 的 `event_types` 模組（`STATE_UPDATED`, `ROUND_RESOLVED`, `GAME_FINISHED` 等）。

---

> **玩家身分辨識**：`backend/src/main.rs` 的 `player_id_middleware` 從請求標頭 `x-player-id`（UUID）解析玩家 ID 並注入 `axum::Extension<Uuid>`，路由以 `axum::Extension(player_id)` 取出。目前無完整登入／token 認證，僅以 `x-player-id` 標頭識別（`backend/src/main.rs`、`backend/src/games/kobayakawa/routes/games.rs`）。