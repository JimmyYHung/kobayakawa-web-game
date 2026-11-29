# kobayakawa-web

小早川（Kobayakawa）3–6 人下注卡牌遊戲的 Web 實作。後端採 Rust + Axum，透過 WebSocket 即時同步遊戲狀態；前端為 React + TypeScript + Vite，另有獨立遊戲大廳 Portal。

## 目錄

- [架構](#架構)
- [技術堆疊](#技術堆疊)
- [環境設定](#環境設定)
- [建置與測試](#建置與測試)
- [正式環境啟動](#正式環境啟動)
- [Docker 部署](#docker-部署)
- [程式碼風格](#程式碼風格)
- [測試規範](#測試規範)
- [安全性注意事項](#安全性注意事項)
- [文件版本](#文件版本)

## 架構

本 Repo 為 monorepo，包含三個可獨立建置的專案：

- **後端（`backend/`）**：Rust 2021、Axum 0.7、Tokio、SQLx（預設 SQLite，可換 PostgreSQL）、Serde、UUID、rand。
- **遊戲前端（`kobayakawa-web/frontend/`）**：React 18、TypeScript、Vite、Zustand、socket.io-client。
- **遊戲大廳（`portal/`）**：React 18、TypeScript、Vite，提供遊戲選擇入口，可跳轉至各遊戲前端。
- **持久化**：以 SQLx 操作 SQLite；用 repository trait pattern 方便替換資料庫。
- **即時性**：WebSocket hub 廣播遊戲事件，伺服器依玩家過濾私有手牌資訊。
- **部署**：Docker Compose、GitHub Actions CI。

### 目錄結構

```
kobayakawa-web-game/
├── README.md
├── AGENTS.md
├── .github/workflows/ci.yml     # backend / frontend / portal / docker / integration
├── backend/                     # 共用後端 crate（kobayakawa-web）
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── docker-compose.yml
│   ├── .env.example
│   ├── debug.config.json
│   ├── migrations/              # 0001_init.sql、0002_add_player_controller.sql
│   ├── src/
│   │   ├── main.rs              # Binary entry，組裝 Router
│   │   ├── lib.rs               # Library crate root
│   │   ├── core/                # 共用基礎設施
│   │   │   ├── config.rs        # AppConfig（APP_* 環境變數）
│   │   │   ├── error.rs         # ApiError / ApiResult
│   │   │   ├── health.rs        # /healthz、/readyz
│   │   │   └── ws/              # hub、message
│   │   └── games/kobayakawa/    # 小早川遊戲模組
│   │       ├── domain/          # card, player, room, game, phase, action, event, rules, ai
│   │       ├── services/        # room_service, game_service, persistence
│   │       ├── repositories/    # room_repository, game_repository
│   │       └── routes/          # rooms, games, ws（error 由 core 重新匯出）
│   └── tests/                   # rules_test, api_test, api_error_test, websocket_test …
├── kobayakawa-web/
│   ├── README.md                # 遊戲說明與 API 文件
│   └── frontend/                # 小早川遊戲前端
│       ├── package.json
│       ├── vite.config.ts
│       └── src/                 # pages, api, ws, state, config, ai
├── portal/                      # 遊戲大廳前端
│   ├── package.json
│   ├── vite.config.ts
│   └── src/                     # pages, components
├── docs/                        # VitePress 技術文件站
└── logos/
```

### 關鍵架構決策

- 後端 `lib.rs` 以 `core`（共用）與 `games::kobayakawa`（遊戲）雙層組織，並在 crate root 重新匯出 `domain`/`services`/`repositories`/`routes`/`ws`，讓既有 `crate::…` 路徑與整合測試維持不變。
- `PersistenceService` 使用 `Arc<SqlitePool>`，讓各 service 能 Clone 共用。
- Repository 與 Service 皆 derive `Clone`，以符合 Axum `State` 需求。
- `main.rs` 採巢狀 router，為各路由群組（room、game、ws）維護獨立 state。
- **Two-step DrawAndDiscard action**：先抽牌（伺服器只把牌回給該 actor），再決定保留。
- **Phase 狀態機**：`Lobby → Setup → Action → Betting → Reveal → Resolution → RoundEnd → (Setup|Finished)`。
- **AI 機制**：`AiScheduler` 綁定 `JoinHandle`，可取消 stale task；`PlayerController`（human / ai）持久化於 `players.controller`。

## 技術堆疊

| 層級 | 技術 | 版本 |
|---|---|---|
| Backend | Rust | 2021 edition |
| Web framework | Axum | 0.7 |
| Async runtime | Tokio | 1.38 |
| Database | SQLx (SQLite/PostgreSQL) | 0.8 |
| Serialization | Serde | 1.0 |
| Game frontend | React | 18.2 |
| Build tool | Vite | 5.0 |
| State management | Zustand | 4.4 |
| Real-time | socket.io-client | 4.7 |
| Portal | React + Vite | 18.2 / 5.0 |
| TypeScript | TypeScript | 5.3 |

## 環境設定

#### 後端啟動

> 解耦後共用後端位於 repo 根目錄的 `backend/`。

```bash
cd backend

# 複製環境變數
cp .env.example .env

# 執行資料庫遷移 (sqlx CLI 讀取 DATABASE_URL，與 APP_DATABASE__URL 對應)
sqlx database create
sqlx migrate run

# 啟動開發伺服器
cargo run
```

伺服器將在 `http://localhost:3000` 啟動。

#### 前端啟動

```bash
cd kobayakawa-web/frontend

# 安裝依賴
npm ci

# 啟動開發伺服器
npm run dev
```

前端將在 `http://localhost:5173` 啟動，並自動代理 API 請求到後端（`backend` 預設 `http://localhost:3000`）。

#### 遊戲大廳入口（Portal）

遊戲選擇大廳已抽離為獨立前端，位於 repo 根目錄的 `portal/`：

```bash
cd portal
npm ci
npm run dev
```

Portal 預設在 `http://localhost:5174` 啟動，點選「小早川」會跳轉到小早川前端
（`VITE_KOBAYAKAWA_URL`，預設 `http://localhost:5173/kobayakawa`）。

#### 除錯模式設定

專案提供了完整的除錯設定系統，可分別控制前端與後端的除錯資訊輸出。

**快速啟用除錯模式**：

```bash
# 後端：修改 debug.config.json
{
  "debug": {
    "enabled": true,
    "log_requests": true,
    "log_database_queries": true,
    "log_websocket_messages": true
  }
}

# 前端：修改 frontend/public/debug.config.json  
{
  "enabled": true,
  "log_api_calls": true,
  "log_state_changes": true,
  "log_websocket_events": true
}
```

詳細設定說明請參閱 [DEBUG_CONFIG.md](DEBUG_CONFIG.md)。

> **注意**：預設值為 `enabled: false`，請勿在生產環境啟用除錯模式。

### Docker 部署

```bash
cd backend

# 建置並啟動（build context 為 repo 根目錄）
docker compose up -d --build

# 查看日誌
docker compose logs -f

# 停止服務
docker compose down

# 連同資料一起清除
docker compose down -v
```

服務將在 `http://localhost:3000` 可用，前端靜態檔案已內建於後端二進制檔中。

### 使用 PostgreSQL

```bash
# 修改 docker-compose.yml 取消註解 postgres 服務
# 修改 .env 設定：
# APP_DATABASE__URL=postgres://kobayakawa:kobayakawa@postgres:5432/kobayakawa

docker compose up -d --build
```

CI 設定檔：`.github/workflows/ci.yml`（backend / frontend / portal / docker / integration）。

## 正式環境啟動

正式環境由**單一後端服務（埠 3000）**同時提供 API、WebSocket 與兩個前端（Portal 與小早川）。後端以 `ServeDir` 提供靜態檔案，兩個前端的建置產物合併到同一個 `STATIC_DIR`。

### 1. 建置兩個前端

兩個前端各自以 `base` 建置到 repo 根目錄的 `static/` 下不同子目錄，避免 assets 路徑衝突：

```bash
# 小早川 -> static/kobayakawa/
cd kobayakawa-web/frontend
npm ci
npm run build

# Portal -> static/portal/
cd ../../portal
npm ci
npm run build
```

建置完成後 `static/` 結構：

```
static/
├── kobayakawa/   # 小早川前端（base: /kobayakawa/）
│   ├── index.html
│   └── assets/
└── portal/       # 遊戲大廳（base: /portal/）
    ├── index.html
    └── assets/
```

### 2. 啟動後端

```bash
cd backend
cargo build --release
STATIC_DIR=../static ./target/release/kobayakawa-web
```

- `STATIC_DIR` 預設為 `static`（相對啟動目錄）；若從 `backend/` 啟動，需指向 `../static`。
- 後端預設監聽 `0.0.0.0:3000`；可用 `APP_SERVER__HOST`、`APP_SERVER__PORT` 覆寫。
- 正式環境建議 `RUST_LOG=warn`（除錯模式預設關閉）。

### 3. 路由行為

| 路徑 | 服務 |
|---|---|
| `/`、`/portal`、`/portal/*` | Portal 遊戲大廳（`static/portal/`） |
| `/kobayakawa`、`/kobayakawa/*` | 小早川前端（`static/kobayakawa/`） |
| `/api/*`、`/ws/rooms/*` | 後端 REST / WebSocket |
| `/healthz`、`/readyz` | 健康檢查 |

> 兩個 SPA 的 client-side 路由皆 fallback 回各自的 `index.html`；其餘路徑 fallback 回 Portal。

### 4. 驗證

```bash
curl -f http://localhost:3000/healthz        # 後端存活
curl -s http://localhost:3000/ | grep title  # 遊戲大廳
curl -s http://localhost:3000/kobayakawa/ | grep title  # 小早川
```

### 5. 反向代理（選用）

若要在 3000 前加 TLS 或自訂網域，將 3000 對外即可（`/api`、`/ws`、靜態全部同源）。WebSocket 需放行 `Upgrade`／`Connection` 標頭。

## 程式碼風格

- Rust：`cargo fmt`、`cargo clippy`。
- TypeScript：ESLint + Prettier（前端）。
- 命名：Rust 用 snake_case，TS 用 camelCase。

## 測試規範

- 後端測試在 `backend/tests/`：`rules_test.rs`、`api_test.rs`、`api_error_test.rs`、`websocket_test.rs`、`room_service_test.rs`、`game_service_test.rs`、`routes_rooms_test.rs`、`routes_games_test.rs`。
- Service / domain 模組內的 inline tests。
- 整合測試使用 `kobayakawa_web::` crate path。
- 前端測試以 Vitest（jsdom）為主，測試與原始碼同目錄。

## 安全性注意事項

- 不得寫死任何 secrets；改用 `.env`（參閱 `backend/.env.example`）。
- SQLx 一律使用參數化查詢。
- WebSocket：伺服器依玩家過濾私有手牌資訊。
- 外部鍵約束要求 room 必須先存在，才能建立 player / game。

## 文件版本

- **文件版本**：3.0.0
- **最後更新**：2026-11-29