# 測試執行摘要

本頁記錄 `backend/` 後端與 `kobayakawa-web/frontend/`、`portal/` 前端的測試盤點與已知盲點。

## 專案路徑

| 項目 | 路徑 | 說明 |
|---|---|---|
| 後端專案根 | `backend/` | Rust + Axum，SQLite，SQLx |
| 遊戲前端專案根 | `kobayakawa-web/frontend/` | React 18 + TypeScript + Vite + Zustand + Vitest |
| 遊戲大廳專案根 | `portal/` | React 18 + TypeScript + Vite + Vitest |

## 測試盤點一覽表

| 層級 | 檢查項目 | 測試數 | 說明 |
|---|---|---|---|
| 後端 inline | `cargo test --lib` | 58 | 散佈於 `src/` 各模組 #[cfg(test)] |
| 後端整合 | `cargo test --all` | 116 | `tests/` 8 個測試檔 |
| 遊戲前端 | `npm test`（Vitest, jsdom） | 67 | 7 個測試檔 |
| 遊戲大廳 | `npm test`（Vitest, jsdom） | 1 | `GameSelectPage.test.tsx` |

### 後端整合測試檔（`backend/tests/`）

| 測試檔案 | 測試數 |
|---|---|
| `api_error_test.rs` | 17 |
| `api_test.rs` | 9 |
| `game_service_test.rs` | 15 |
| `room_service_test.rs` | 18 |
| `routes_games_test.rs` | 12 |
| `routes_rooms_test.rs` | 21 |
| `rules_test.rs` | 18 |
| `websocket_test.rs` | 6 |

### 後端 inline 測試（`backend/src/`，`#[cfg(test)]`）

| 模組 | 測試數 |
|---|---|
| `domain/rules.rs` | 14 |
| `domain/ai.rs` | 9 |
| `services/persistence.rs` | 8 |
| `domain/player.rs` | 4 |
| `core/ws/hub.rs` | 3 |
| `domain/game.rs` | 3 |
| `domain/card.rs` | 3 |
| `services/game_service.rs` | 3 |
| `services/room_service.rs` | 3 |
| `domain/action.rs` | 2 |
| `domain/room.rs` | 2 |
| `core/ws/message.rs` | 2 |
| `domain/event.rs` | 1 |
| `domain/phase.rs` | 1 |
| `repositories/game_repository.rs` | 1 |
| `repositories/room_repository.rs` | 1 |

### 遊戲前端測試（`kobayakawa-web/frontend/src/`）

| 檔案 | 測試數 | 環境 |
|---|---|---|
| `state/gameStore.test.ts` | 19 | jsdom |
| `ai/strategies.test.ts` | 10 | jsdom |
| `ws/client.test.ts` | 10 | jsdom |
| `pages/GameRoom.test.tsx` | 9 | jsdom |
| `state/authStore.test.ts` | 8 | jsdom |
| `pages/Lobby.test.tsx` | 7 | jsdom |
| `ai/scheduler.test.ts` | 4 | jsdom |

### 遊戲大廳測試（`portal/src/`）

| 檔案 | 測試數 | 環境 |
|---|---|---|
| `pages/GameSelectPage.test.tsx` | 1 | jsdom |

## 測試設計規範

- 後端測試使用 `sqlite::memory:`，dev-dependency 有 `pretty_assertions`、`mockall`、`wiremock`、`tokio-test`。
- 測試獨立、可重複執行、無順序依賴，不得硬編碼隨時間變動的資料。
- 前端禁止生產程式碼使用 `: any` / `as any`；成員存取禁止 inline cast（`ts-no-inline-cast-access`）。
- 後端 CI 執行：`cargo test --all`、`cargo clippy -- -D warnings`、`cargo fmt --check`。
- 前端 CI 執行：`npm test`（`vitest run`, jsdom, `tests/setup.ts`）；portal 亦同。

## 潛在盲點與建議

| 項目 | 說明 |
|---|---|
| 後端 `cargo test --all` 編譯時間 | 獨立測試 crate 編譯較久，建議在 GitHub Actions 或資源較多的機器執行完整 `cargo test --all`。 |
| `routes/games.rs::get_game_events` 未註冊路由 | handler 已實作但 `main.rs` 未掛上 `GET /api/games/:game_id/events`；需要時補註冊並補測試。 |
| 前端頁面測試 `useNavigate` mock | 使用 `vi.fn() as any`（測試 seam 允許型別斷言），非生產程式碼，可接受。 |

## 執行指令

```bash
# 後端
cd backend
cargo test --lib            # 快速驗證（58 inline 測試）
cargo clippy -- -D warnings # CI 要求
cargo fmt                   # 格式化
cargo test --all            # 完整（116 整合測試，建議 CI 執行）

# 遊戲前端
cd kobayakawa-web/frontend
npm test                    # 67 測試
npx tsc --noEmit            # 型別檢查

# 遊戲大廳
cd portal
npm test                    # 1 測試
```

**最後更新**：2026-11-29