# 架構設計

## 設計原則與約束

| 原則 | 說明 | 來源 |
|---|---|---|
| 伺服器過濾私人資訊 | WebSocket 廣播時，每個玩家只收到可見的公開狀態，手牌不洩漏 | `backend/src/core/ws/hub.rs`、`backend/src/core/ws/message.rs` |
| 動作兩步驟確認 | DrawAndDiscard 先抽牌再決定保留哪一張，伺服器中介 | `backend/src/games/kobayakawa/domain/action.rs` |
| 階段狀態機嚴格 | 只有對應 Phase 才能執行動作／下注，違反回傳 `InvalidPhase` | `backend/src/games/kobayakawa/domain/phase.rs` |
| SQLite 預設儲存 | 透過 SQLx + migrations，支援 PostgreSQL 切換 | `backend/src/core/config.rs`、`backend/migrations/` |
| 錯誤統一轉換 | 所有領域／儲存錯誤統一轉為 `ApiError` 對應 HTTP 狀態碼 | `backend/src/core/error.rs` |

## 模組劃分

後端 crate 以 `core`（共用基礎設施）與 `games::kobayakawa`（遊戲模組）雙層組織，`lib.rs` 在 crate root 重新匯出遊戲子模組，讓 `crate::domain`、`crate::services` 等既有路徑持續可用。

| 模組 | 職責 | 路徑 | 主要依賴 |
|---|---|---|---|
| core::config | 應用組態載入（`APP_*` 環境變數） | `backend/src/core/config.rs` | `config` crate |
| core::error | `ApiError` / `ApiResult` 與 HTTP 轉換 | `backend/src/core/error.rs` | `axum`、`thiserror` |
| core::health | 存活／就緒檢查 | `backend/src/core/health.rs` | `axum` |
| core::ws | WebSocket 中樞與訊息定義 | `backend/src/core/ws/` | `domain` |
| domain | 遊戲領域模型（卡片、玩家、房間、遊戲、階段、動作、事件、規則、AI） | `backend/src/games/kobayakawa/domain/` | 內部互相 |
| repositories | 資料庫 CRUD（房間、遊戲） | `backend/src/games/kobayakawa/repositories/` | `services::persistence` |
| services | 業務邏輯（房間服務、遊戲服務、持久化） | `backend/src/games/kobayakawa/services/` | `repositories`、`domain`、`ws` |
| routes | HTTP REST 與 WebSocket 路由 | `backend/src/games/kobayakawa/routes/` | `services`、`core::ws`、`core::error` |

## 模組依賴關係圖

這張圖回答：各模組誰依賴誰，箭頭方向代表「依賴於」。

```mermaid
flowchart TD
    main[main.rs<br/>組裝 Router] --> routes[routes<br/>rooms / games / ws]
    main --> services[services<br/>RoomService / GameService / PersistenceService]
    main --> ws[core::ws<br/>WsHub]
    routes --> services
    routes --> ws
    routes --> err[core::error<br/>ApiError]
    services --> repositories[repositories<br/>RoomRepository / GameRepository]
    services --> domain[domain<br/>領域模型與規則]
    repositories --> persistence[PersistenceService<br/>SqlitePool]
    persistence --> db[(SQLite<br/>kobayakawa.db)]
    ws --> domain
    style main fill:#e1f5fe,stroke:#01579b
    style services fill:#e8f5e9,stroke:#1b5e20
    style db fill:#fff3e0,stroke:#e65100
```

**讀圖重點**：`main.rs` 是唯一入口，它實例化各服務並組裝路由。`routes` 只依賴 `services` 與 `core::ws`，不直接碰資料庫；資料庫存取經 `PersistenceService` → `SqlitePool` 統一流程。`domain` 純粹是純 Rust 類型與規則，不依賴 Axum 與 SQLx，方便獨立測試。

## 資料流圖

這張圖回答：一個 HTTP / WebSocket 請求如何流經系統，直到回應客戶端。

```mermaid
flowchart LR
    client(["客戶端<br/>瀏覽器"])
    subgraph sv["伺服器處理"]
        mw[Middleware<br/>Trace / CORS / Request-ID]
        rt[Route Handler<br/>backend/src/games/kobayakawa/routes/]
        svc[Service<br/>backend/src/games/kobayakawa/services/]
        repo[Repository<br/>backend/src/games/kobayakawa/repositories/]
        db[(SQLite)]
    end
    subgraph ws["WebSocket 廣播"]
        hub[WsHub<br/>backend/src/core/ws/hub.rs]
    end
    client -->|HTTP / WS| mw
    mw --> rt
    rt --> svc
    svc --> repo
    repo <--> db
    svc --> hub
    hub -->|推播 ServerMessage| client
```

**讀圖重點**：請求先經 Axum Middleware（請求 ID、追蹤、CORS），再到 Route Handler，業務邏輯由 Service 決定，Repository 負責資料庫讀寫。遊戲狀態變更後，Service 透過 `WsHub` 將 `ServerMessage` 廣播到房間內所有連線的客戶端。

## 關鍵流程：一次 DrawAndDiscard 動作

這張時序圖回答：玩家執行「抽牌 → 決定保留哪張」的兩步驟，伺服器與客戶端如何交換訊息？

```mermaid
sequenceDiagram
    autonumber
    actor P as 玩家（瀏覽器）
    participant WS as WebSocket 連線
    participant Hub as WsHub
    participant GS as GameService
    participant Rules as Rules
    participant DB as PersistenceService / SQLite

    P->>WS: ClientMessage: Action { type: draw_and_discard, keep: null }
    WS->>Hub: 轉送訊息
    Hub->>GS: process_action(game_id, player_id, Action)
    GS->>Rules: validate & apply draw
    Rules-->>GS: 回傳新 Game 狀態（抽到的牌只對行動者可見）
    GS->>DB: 儲存遊戲狀態
    DB-->>GS: ok
    GS-->>Hub: ServerMessage: state_updated（含該玩家手牌）
    Hub-->>P: 廣播至該玩家（其他玩家不見抽到的牌）
    P->>WS: ClientMessage: Action { type: draw_and_discard, keep: hand }
    WS->>Hub: 轉送訊息
    Hub->>GS: process_action(game_id, player_id, Action)
    GS->>Rules: validate & apply keep decision
    Rules-->>GS: 回傳新 Game 狀態
    GS->>DB: 儲存遊戲狀態
    DB-->>GS: ok
    GS-->>Hub: ServerMessage: state_updated
    Hub-->>P: 廣播至房間所有玩家
```

**讀圖重點**：第一步抽牌時，伺服器僅將抽到的牌傳給行動者；第二步提交 Keep 決策後，新狀態廣播至整個房間。`Rules` 純粹驗證與套用規則，不直接與資料庫或 WebSocket 互動。

## 資料模型（erDiagram）

這張圖回答：資料庫四表之間的關聯與欄位歸屬。

```mermaid
erDiagram
    rooms ||--o{ players : "contains"
    rooms ||--o{ games : "hosts"
    games ||--o{ game_events : "records"

    rooms {
        text id PK
        text code UK
        text host_player_id
        text status
        int max_players
        text settings_json
        text created_at
        text updated_at
    }
    players {
        text id PK
        text room_id FK
        int seat
        text name
        text token_hash
        boolean connected
        text joined_at
        text last_seen_at
        boolean is_ready
        text controller
    }
    games {
        text id PK
        text room_id FK
        text status
        int round
        text phase
        text state_json
        text created_at
        text updated_at
    }
    game_events {
        text id PK
        text game_id FK
        int round
        text phase
        text event_type
        text payload_json
        text created_at
    }
```

**讀圖重點**：`rooms` 是根實體，`players` 與 `games` 皆依附於房間，`game_events` 記錄每局遊戲的事件流。外鍵皆使用 `ON DELETE CASCADE`（`backend/migrations/0001_init.sql`）；`players.controller` 欄位由 `backend/migrations/0002_add_player_controller.sql` 新增，標示人類玩家或 AI。

## 階段狀態機

這張圖回答：遊戲在哪些階段之間轉換，什麼條件允許動作或下注？

```mermaid
stateDiagram-v2
    [*] --> Lobby
    Lobby --> Setup : start_game
    Setup --> Action : 發牌完成
    Action --> Betting : 所有玩家完成動作
    Betting --> Reveal : 所有下注完成
    Reveal --> Resolution : 牌面公開
    Resolution --> RoundEnd : 計分
    RoundEnd --> Setup : 下一輪（非第 7 輪）
    RoundEnd --> Finished : 第 7 輪結束
    Finished --> [*]
    state Action {
        [*] --> WaitingDraw
        WaitingDraw --> WaitingKeep : 抽牌
        WaitingKeep --> [*] : 保留決定
    }
```

**讀圖重點**：`Action` 階段內部又細分為「等待抽牌」與「等待保留決定」兩個子狀態，對應 `Action::DrawAndDiscard { keep: None }` 與 `{ keep: Some(_) }`（`backend/src/games/kobayakawa/domain/action.rs`、`backend/src/games/kobayakawa/domain/phase.rs`）。

## 關鍵設計決策與取捨

| 決策 | 取捨說明 | 來源 |
|---|---|---|
| SQLite 預設 | 單檔儲存，零外部服務；需 PostgreSQL 時切換 `APP_DATABASE__URL` | `backend/.env.example`、`backend/docker-compose.yml` |
| WebSocket 廣播 + HTTP REST | 即時狀態同步用 WebSocket，房間／遊戲 CRUD 用 REST | `backend/src/games/kobayakawa/routes/`、`backend/src/core/ws/` |
| PersistenceService 以 `Arc<SqlitePool>` Clone | 方便在 Axum State 與 Service 間傳遞 | `backend/src/games/kobayakawa/services/persistence.rs` |
| AiScheduler 綁定 `JoinHandle` | AI 回合可取消，避免 stale task 變更狀態 | `backend/src/games/kobayakawa/services/game_service.rs` |
| 雙層 crate 組織 | `core` 共用、`games::kobayakawa` 遊戲專屬；crate root 重新匯出維持相容 | `backend/src/lib.rs` |