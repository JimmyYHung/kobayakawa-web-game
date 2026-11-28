# kobayakawa-web

小早川（Kobayakawa）3–6 人下注卡牌遊戲的 Web 實作。後端採 Rust + Axum，透過 WebSocket 即時同步遊戲狀態；前端為 React + TypeScript + Vite。

## 目錄

- [架構](#架構)
- [技術堆疊](#技術堆疊)
- [環境設定](#環境設定)
- [建置與測試](#建置與測試)
- [Docker 部署](#docker-部署)
- [程式碼風格](#程式碼風格)
- [測試規範](#測試規範)
- [安全性注意事項](#安全性注意事項)
- [Commit 訊息格式](#commit-訊息格式)
- [Agent Skills](#agent-skills)
- [文件版本](#文件版本)

## 架構

- **後端**：Rust 2021、Axum 0.7、Tokio、SQLx（預設 SQLite，可換 PostgreSQL）、Serde、UUID、rand。
- **前端**：React 18、TypeScript、Vite、Zustand。
- **持久化**：以 SQLx 操作 SQLite；用 repository trait pattern 方便替換資料庫。
- **即時性**：WebSocket hub 廣播遊戲事件，伺服器依玩家過濾私有手牌資訊。
- **部署**：Docker Compose、GitHub Actions CI。

### 目錄結構

```
kobayakawa-web/
├── Cargo.toml
├── Dockerfile
├── docker-compose.yml
├── README.md
├── .env.example
├── .github/workflows/ci.yml
├── migrations/0001_init.sql
├── src/
│   ├── main.rs          # Binary entry, router assembly
│   ├── lib.rs           # Library crate root
│   ├── config.rs        # AppConfig
│   ├── routes/          # health, rooms, games, ws
│   ├── domain/          # card, player, room, game, phase, action, event, rules
│   ├── services/        # room_service, game_service, persistence
│   ├── repositories/    # room_repository, game_repository
│   └── ws/              # hub, message
├── tests/               # rules_test, api_test, websocket_test
└── frontend/
    ├── package.json
    ├── vite.config.ts
    └── src/
```

### 關鍵架構決策

- `PersistenceService` 使用 `Arc<SqlitePool>`，讓各 service 能 Clone 共用。
- Repository 與 Service 皆 derive `Clone`，以符合 Axum `State` 需求。
- `main.rs` 採巢狀 router，為各路由群組（room、game、ws）維護獨立 state。
- **Two-step DrawAndDiscard action**：先抽牌（伺服器只把牌回給該 actor），再決定保留。
- **Phase 狀態機**：`Lobby → Setup → Action → Betting → Reveal → Resolution → RoundEnd → (Setup|Finished)`。

## 技術堆疊

| 層級 | 技術 | 版本 |
|---|---|---|
| Backend | Rust | 2021 edition |
| Web framework | Axum | 0.7 |
| Async runtime | Tokio | 1.38 |
| Database | SQLx (SQLite/PostgreSQL) | 0.8 |
| Serialization | Serde | 1.0 |
| Frontend | React | 18.2 |
| Build tool | Vite | 5.0 |
| State management | Zustand | 4.4 |
| Real-time | socket.io-client | 4.7 |
| TypeScript | TypeScript | 5.3 |

## 環境設定

```bash
cd kobayakawa-web
# Rust 2021 edition；需先安裝 cargo / rustc
cargo build
```

前端：

```bash
cd frontend
npm ci
npm run build
```

## 建置與測試

```bash
cargo test          # 全部 unit + integration + websocket 測試
cargo check         # 只做型別檢查，不建置
```

## Docker 部署

```bash
docker compose up -d --build
```

CI 設定檔：`.github/workflows/ci.yml`。

## 程式碼風格

- Rust：`cargo fmt`、`cargo clippy`。
- TypeScript：ESLint + Prettier（前端）。
- 命名：Rust 用 snake_case，TS 用 camelCase。

## 測試規範

- `tests/` 目錄：`rules_test.rs`、`api_test.rs`、`websocket_test.rs`。
- Service 模組內的 inline tests。
- 整合測試使用 `kobayakawa_web::` crate path。

## 安全性注意事項

- 不得寫死任何 secrets；改用 `.env`（參閱 `.env.example`）。
- SQLx 一律使用參數化查詢。
- WebSocket：伺服器依玩家過濾私有手牌資訊。
- 外部鍵約束要求 room 必須先存在，才能建立 player / game。

## 文件版本

- **文件版本**：2.0.0
- **最後更新**：2026-11-18