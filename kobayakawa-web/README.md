# 小早川 (Kobayakawa) - 網頁版桌遊

一個基於 Rust + Axum + React 的即時多人線上桌遊實作，支援 3-6 人遊玩。

![Kobayakawa](https://img.shields.io/badge/Game-Kobayakawa-red)
![Rust](https://img.shields.io/badge/Rust-1.78+-orange)
![React](https://img.shields.io/badge/React-18-blue)
![License](https://img.shields.io/badge/License-MIT-green)

## 專案簡介

《小早川》是一款 3-6 人的輕策略、心理戰與下注卡牌遊戲。玩家需在有限資訊下決定換牌、更換公共牌或下注，透過心理博弈爭取勝利。

### 核心特色

- 🎮 **完整遊戲規則實作** - 忠實還原實體桌遊體驗
- ⚡ **即時多人對戰** - WebSocket 同步遊戲狀態，延遲 < 200ms
- 🔒 **資訊隱藏機制** - 伺服器端過濾，確保手牌不洩漏
- 🐳 **一鍵部署** - Docker Compose 支援 SQLite/PostgreSQL
- 🧪 **完整測試覆蓋** - 單元測試、整合測試、WebSocket 測試
- 📱 **響應式設計** - 支援桌機與手機瀏覽器

## 系統架構

```
┌─────────────────────────────────────────────────────────────────┐
│                        Client (Browser)                          │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │
│  │   React     │  │  Zustand    │  │    Socket.io Client     │  │
│  │   Components│◄─┤  State Mgmt │──┤    WebSocket Connection │  │
│  └─────────────┘  └─────────────┘  └─────────────────────────┘  │
└────────────────────────────────┬────────────────────────────────┘
                                 │ HTTPS / WSS
                                 ▼
┌─────────────────────────────────────────────────────────────────┐
│                        Server (Rust + Axum)                      │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │
│  │   REST API  │  │  WebSocket  │  │    Game Engine          │  │
│  │   (Axum)    │◄─┤    Hub      │──┤    (Rules Module)       │  │
│  └─────────────┘  └─────────────┘  └─────────────────────────┘  │
│         │                │                    │                  │
│         ▼                ▼                    ▼                  │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │                    Persistence Layer                     │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐   │    │
│  │  │   Rooms     │  │   Games     │  │   Events        │   │    │
│  │  │  (SQLx)     │  │  (SQLx)     │  │  (SQLx)         │   │    │
│  │  └─────────────┘  └─────────────┘  └─────────────────┘   │    │
│  └─────────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────────┘
                                 │
                                 ▼
┌─────────────────────────────────────────────────────────────────┐
│                        Database (SQLite/PostgreSQL)              │
└─────────────────────────────────────────────────────────────────┘
```

## 快速開始

### 本地開發

#### 前置需求

- Rust 1.78+ (`rustup install stable`)
- Node.js 20+ (`nvm install 20`)
- SQLite3 (`apt-get install sqlite3` / `brew install sqlite3`)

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

## API 文件

### 健康檢查

| 方法 | 路徑 | 說明 |
|------|------|------|
| GET | `/healthz` | 服務健康檢查 |
| GET | `/readyz` | 就緒檢查 |

### 房間管理

| 方法 | 路徑 | 說明 |
|------|------|------|
| POST | `/api/rooms` | 建立房間 |
| GET | `/api/rooms/:room_id` | 取得房間資訊 |
| GET | `/api/rooms/code/:code` | 透過代碼取得房間 |
| POST | `/api/rooms/:room_id/join` | 加入房間 |
| POST | `/api/rooms/code/:code/join` | 透過代碼加入 |
| POST | `/api/rooms/code/:code/join-ai` | 透過代碼加入 AI 玩家 |
| POST | `/api/rooms/:room_id/leave` | 離開房間 |
| POST | `/api/rooms/:room_id/ready` | 準備/取消準備 |
| POST | `/api/rooms/:room_id/start` | 開始遊戲 (房主) |
| POST | `/api/rooms/:room_id/settings` | 更新房間設定 |

#### 建立房間請求
```json
POST /api/rooms
{
  "host_name": "玩家名稱",
  "max_players": 4
}
```

#### 回應格式
```json
{
  "ok": true,
  "data": {
    "room": { ... },
    "player_id": "uuid",
    "token": "auth_token"
  }
}
```

### 遊戲操作

| 方法 | 路徑 | 說明 |
|------|------|------|
| POST | `/api/games/:game_id/action` | 執行行動 |
| POST | `/api/games/:game_id/bet` | 提交下注 |
| POST | `/api/games/:game_id/resolve` | 觸發結算 |
| POST | `/api/games/:game_id/continue` | 進入下一輪／繼續遊戲 |
| POST | `/api/games/:game_id/controller` | 設定玩家控制器（人類 / AI） |
| GET | `/api/games/:game_id/state` | 取得可見遊戲狀態 |
| GET | `/api/games/:game_id/events` | 取得事件歷史 |
| POST | `/api/games/:game_id/action/timeout` | 行動逾時處理 |
| POST | `/api/games/:game_id/bet/timeout` | 下注逾時處理 |

#### 行動請求
```json
POST /api/games/:game_id/action
{
  "request_id": "uuid",
  "action": {
    "type": "draw_and_discard",
    "keep": null
  }
}
```

```json
// 第二步：決定保留哪張牌
{
  "request_id": "uuid",
  "action": {
    "type": "draw_and_discard",
    "keep": "hand"  // 或 "drawn"
  }
}
```

```json
// 更換小早川
{
  "request_id": "uuid",
  "action": {
    "type": "replace_kobayakawa"
  }
}
```

#### 下注請求
```json
POST /api/games/:game_id/bet
{
  "request_id": "uuid",
  "decision": "fight"  // 或 "pass"
}
```

### 錯誤代碼

| 代碼 | HTTP 狀態 | 說明 |
|------|-----------|------|
| `ROOM_NOT_FOUND` | 404 | 房間不存在 |
| `ROOM_FULL` | 400 | 房間已滿 |
| `PLAYER_NOT_IN_ROOM` | 400 | 玩家不在房間 |
| `NOT_YOUR_TURN` | 400 | 非您的回合 |
| `INVALID_PHASE` | 400 | 遊戲階段錯誤 |
| `INVALID_ACTION` | 400 | 無效行動 |
| `INSUFFICIENT_COINS` | 400 | 金幣不足 |
| `PLAYER_ALREADY_IN_ROOM` | 400 | 玩家已在房間內 |
| `NOT_HOST` | 403 | 非房主 |
| `GAME_IN_PROGRESS` | 400 | 遊戲已進行中 |
| `INVALID_PLAYER_COUNT` | 400 | 玩家數不符合 3–6 人 |
| `DUPLICATE_REQUEST` | 409 | 重複請求 |
| `VALIDATION_ERROR` | 400 | 驗證失敗 |
| `UNAUTHORIZED` | 401 | 未授權 |
| `RATE_LIMITED` | 429 | 請求過於頻繁 |
| `INTERNAL_ERROR` | 500 | 伺服器內部錯誤 |

> 錯誤碼對應後端 `ApiError`（`backend/src/core/error.rs`）的 `IntoResponse` 實作；實際 HTTP 狀態以該表為準。

## WebSocket 事件

### 連線
```
WS /ws/rooms/:room_id?player_id=:player_id&token=:token
```

### 伺服器推送事件類型

| 事件類型 | 說明 | Payload |
|----------|------|---------|
| `state_updated` | 完整遊戲狀態更新 | `visible_state` |
| `room_updated` | 房間資訊更新 | `room` |
| `player_joined` | 玩家加入 | `player` |
| `player_left` | 玩家離開 | `player_id`, `new_host` |
| `host_changed` | 房主變更 | `new_host_id` |
| `player_ready` | 玩家準備狀態 | `player_id`, `ready` |
| `game_started` | 遊戲開始 | `game_id` |
| `phase_changed` | 階段變更 | `phase`, `round` |
| `turn_changed` | 回合變更 | `current_actor`, `player_id` |
| `card_drawn` | 抽牌 | `player_id`, `card`, `visible_to` |
| `card_discarded` | 棄牌 | `player_id`, `discarded_card`, `kept_card` |
| `kobayakawa_replaced` | 小早川更換 | `old_kobayakawa`, `new_kobayakawa` |
| `bet_submitted` | 下注提交 | `player_id`, `decision` |
| `all_bets_submitted` | 全部下注完成 | - |
| `cards_revealed` | 翻牌 | `revealed` |
| `round_resolved` | 回合結算 | `winner`, `details` |
| `game_finished` | 遊戲結束 | `winner`, `final_scores` |
| `error` | 錯誤 | `code`, `message`, `request_id` |

### 隱私原則

伺服器推送的 `visible_state` 依玩家身分過濾：

- ✅ 可見：自己的手牌、金幣、公開棄牌、小早川、獎池、其他玩家公開資訊
- ❌ 不可見：其他玩家手牌、牌庫順序、未公開的行動選擇
- 🔓 Reveal 階段後：所有參戰者手牌公開
- 🔓 結算後：完整結算資訊公開

## 遊戲規則

### 遊戲設置

1. 3-6 人建立房間
2. 洗牌 21 張數字牌 (1-21)
3. 每位玩家發 1 張暗牌
4. 翻開 1 張牌作為「小早川」
5. 每位玩家獲得 4 枚金幣
6. 中央獎池放置 8 枚金幣
7. 隨機決定起始玩家

### 回合流程 (共 7 回合)

```
Setup → Action → Betting → Reveal → Resolution → RoundEnd
                              ↓
                         (回合 < 7) → Setup
                              ↓
                         (回合 = 7) → Finished
```

#### 行動階段 (依順時針)

每位玩家必須選擇：

| 行動 | 效果 |
|------|------|
| `DrawAndDiscard` | 抽 1 張牌，與手牌二選一，另一張公開棄牌 |
| `ReplaceKobayakawa` | 翻開 1 張牌取代小早川，舊牌進共用棄牌堆 |

> `DrawAndDiscard` 為兩步驟：先抽牌 (伺服器僅回傳給本人)，再決定保留哪張。

#### 下注階段

- `Fight`：投入 1 金幣參戰 (第 7 回合為 2 金幣)
- `Pass`：不參戰
- 同時決定，UI 僅顯示「已決定/尚未決定」
- 金幣為 0 時只能 Pass (第 7 回合僅 1 金幣仍可 Fight)

#### 結算規則

1. 參戰者中手牌最小者獲得小早川加成：`有效值 = 手牌 + 小早川`
2. 其他參戰者有效值 = 手牌
3. 有效值最高者獲勝
4. 平手時：較早行動順位者勝 (起始玩家優先)
5. 贏家獲得：所有下注金幣 + 獎池 1 枚獎勵 (第 7 回合為 2 枚)
6. 贏家成為下一回合起始玩家

### 特殊規則

- **牌庫耗盡**：將共用棄牌堆 + 所有玩家公開棄牌合併洗回
- **第 7 回合**：獎池固定 2 金幣，下注/獎勵雙倍
- **無人參戰**：獎池累積到下一回合
- **逾時處理**：行動 60 秒自動執行 DrawAndDiscard 保留原牌；下注 30 秒自動 Pass

### 勝利條件

1. 7 回合結束，金幣最多者獲勝
2. 平手依序：最後回合獲勝者 > 累積獲勝回合數 > 房主優先

## 測試

### 後端測試

```bash
cd backend

# 執行所有測試
cargo test

# 僅執行單元測試
cargo test --lib

# 僅執行整合測試
cargo test --test api_test
cargo test --test websocket_test

# 顯示測試覆蓋率 (需安裝 cargo-tarpaulin)
cargo tarpaulin --out Html
```

### 前端測試

```bash
cd kobayakawa-web/frontend

# 執行測試
npm test

# 執行測試並顯示 UI
npm run test:ui

# 型別檢查
npx tsc --noEmit
```

### Portal 測試

```bash
cd portal
npm test
```

### 程式碼品質

```bash
cd backend

# 格式檢查
cargo fmt --check

# 靜態分析
cargo clippy -- -D warnings

# 前端建置檢查
cd kobayakawa-web/frontend && npm run build
```

## 專案結構

```
kobayakawa-web-game/
├── backend/                       # 共用後端 crate
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── docker-compose.yml
│   ├── .env.example
│   ├── migrations/                # 0001_init.sql、0002_add_player_controller.sql
│   ├── src/
│   │   ├── main.rs               # 入口點、Router 組裝
│   │   ├── lib.rs                # crate root（core + games::kobayakawa）
│   │   ├── core/                 # 共用基礎設施
│   │   │   ├── config.rs         # 設定管理
│   │   │   ├── error.rs          # ApiError / ApiResult
│   │   │   ├── health.rs         # /healthz、/readyz
│   │   │   └── ws/               # hub.rs、message.rs
│   │   └── games/kobayakawa/
│   │       ├── domain/           # card/player/room/game/phase/action/event/rules/ai
│   │       ├── services/         # room_service/game_service/persistence
│   │       ├── repositories/     # room_repository/game_repository
│   │       └── routes/           # rooms/games/ws
│   └── tests/                    # 整合測試（rules/api/websocket/…）
├── kobayakawa-web/
│   ├── README.md
│   └── frontend/                 # 小早川遊戲前端
│       ├── package.json
│       ├── vite.config.ts
│       └── src/                  # api/ws/state/pages/config/ai
├── portal/                       # 遊戲大廳前端
│   ├── package.json
│   ├── vite.config.ts
│   └── src/                      # pages/components
├── docs/                         # VitePress 技術文件站
└── .github/workflows/ci.yml      # CI/CD
```

## 開發指南

### 新增遊戲規則

1. 修改 `backend/src/games/kobayakawa/domain/rules.rs` 中的純函式
2. 在 `tests/rules_test.rs` 新增對應測試
3. 執行 `cargo test` 驗證

### 新增 API 端點

1. 在 `backend/src/games/kobayakawa/routes/` 新增或修改路由檔案
2. 在 `backend/src/games/kobayakawa/services/` 實作業務邏輯
3. 更新前端 `kobayakawa-web/frontend/src/api/client.ts`

### 新增 WebSocket 事件

1. 在 `backend/src/core/ws/message.rs` 定義訊息類型
2. 在 `backend/src/core/ws/hub.rs` 實作廣播邏輯
3. 在前端 `kobayakawa-web/frontend/src/ws/client.ts` 處理事件

### 資料庫遷移

```bash
# 建立新遷移
sqlx migrate add -r description

# 執行遷移 (sqlx CLI 讀取 DATABASE_URL)
DATABASE_URL="sqlite:kobayakawa.db" sqlx migrate run
```

## 部署檢查清單

- [ ] 設定生產環境 `.env`
- [ ] 配置反向代理 (Nginx/Caddy) - SSL、WebSocket 支援
- [ ] 設定資料庫備份策略
- [ ] 配置監控與日誌收集
- [ ] 設定速率限制參數
- [ ] 測試斷線重連功能
- [ ] 壓力測試驗證效能

## 效能基準

| 指標 | 目標 | 實測 |
|------|------|------|
| API 回應時間 (P99) | < 100ms | ~15ms |
| WebSocket 廣播延遲 | < 200ms | ~5ms |
| 並發房間數 | 100+ | 200+ |
| 每秒請求數 | 200+ | 500+ |
| 記憶體使用量 | < 100MB | ~45MB |

## 授權

MIT License - 詳見 [LICENSE](LICENSE)

## 致謝

- 原版桌遊設計：Jun Sasaki
- 遊戲發行：Oink Games
- 開發框架：Axum, React, Tokio, SQLx

---

**享受遊戲！** 🎲 如有問題請開 Issue 或 PR。