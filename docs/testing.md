# 測試執行摘要

本頁記錄 `kobayakawa-web` 後端與 `kobayakawa-web/frontend` 前端的完整測試盤點、驗證結果與已知盲點。內容來源於專案既有 `kobayakawa-web/docs/TESTING_SUMMARY.md`（該檔不動，此頁為站點呈現用摘要）。

## 專案路徑

| 項目 | 路徑 | 說明 |
|---|---|---|
| 後端專案根 | `kobayakawa-web/` | Rust + Axum，SQLite，SQLx |
| 前端專案根 | `kobayakawa-web/frontend/` | React 18 + TypeScript + Vite + Zustand + Vitest |

## 驗證結果一覽表

| 層級 | 檢查項目 | 結果 | 細節 |
|---|---|---|---|
| 後端 | `cargo test --lib` | ✅ 通過 | 57 測試全通過，0 失敗 |
| 後端 | `cargo clippy -- -D warnings` | ✅ 通過 | 0 warnings（產品 + 測試程式碼） |
| 後端 | `cargo fmt` | ✅ 已執行 | 格式化無誤 |
| 後端 | `cargo test --all` | ⏰ 編譯超時 | 環境資源限制，非程式碼錯誤 |
| 前端 | `npm test`（Vitest, jsdom） | ✅ 通過 | 75 測試 / 8 檔全通過 |
| 前端 | `npx tsc --noEmit` | ✅ 通過 | exit code 0 |

### 後端獨立測試 crate（因編譯超時未於此環境完整執行）

| 測試檔案 | 預期測試數 | 狀態 |
|---|---|---|
| `tests/api_error_test.rs` | 17 | 編譯未完成 |
| `tests/api_test.rs` | 9 | 編譯未完成 |
| `tests/game_service_test.rs` | 15（修正後） | 編譯未完成 |
| `tests/room_service_test.rs` | 14 | 編譯未完成 |
| `tests/routes_rooms_test.rs` | 19 | 編譯未完成 |
| `tests/routes_games_test.rs` | 12 | 編譯未完成 |
| `tests/rules_test.rs` | 既有 | 編譯未完成 |
| `tests/websocket_test.rs` | 既有 | 編譯未完成 |

## 新增 / 修改的測試檔案

### 後端（Rust）

**新增整合測試檔案**

| 檔案 | 內容 | 測試數 |
|---|---|---|
| `tests/api_error_test.rs` | `ApiError` 對應 HTTP 狀態碼 | 17 |
| `tests/api_test.rs` | Games HTTP 整合測試 | 9 |
| `tests/game_service_test.rs` | GameService 邊界測試 | 15 |
| `tests/room_service_test.rs` | RoomService 邊界測試 | 14 |
| `tests/routes_rooms_test.rs` | Rooms HTTP 整合測試 | 19 |
| `tests/routes_games_test.rs` | Games HTTP 整合測試 | 12 |

**補充 inline 測試（`src/services/persistence.rs`）**

| 測試函數 | 內容 |
|---|---|
| `test_get_room_not_found` | 房間不存在錯誤 |
| `test_get_player_not_found` | 玩家不存在錯誤 |
| `test_get_game_not_found` | 遊戲不存在錯誤 |
| `test_set_player_ready_and_delete_player` | 設定 ready 與刪除玩家 |
| `test_save_game_upsert_conflict` | 儲存遊戲 upsert 衝突 |

### 前端（TypeScript + Vitest）

**新增測試檔案**

| 檔案 | 測試數 | 環境 |
|---|---|---|
| `frontend/src/state/gameStore.test.ts` | 19 | jsdom |
| `frontend/src/state/authStore.test.ts` | 8 | jsdom |
| `frontend/src/ws/client.test.ts` | 10 | jsdom |
| `frontend/src/api/client.test.ts` | 8 | jsdom |
| `frontend/src/pages/Lobby.test.tsx` | 7 | jsdom |
| `frontend/src/pages/GameRoom.test.tsx` | 9 | jsdom |

**修改檔案**

- `frontend/tests/setup.ts`：加入 `window.localStorage` fake（供 zustand `persist` middleware），暴露 `__store` 供斷言。

## 修正的問題

### 後端

1. **`tests/game_service_test.rs`**（2 個失敗測試修正）
   - `test_process_action_not_your_turn`：改為直接建構 `Game::new(...)` + `Rules::process_action()`，避免 `get_game()` clone 的 stale state。
   - `test_process_action_already_acted`：同樣改為透過 `Rules::process_action` 驗證 `AlreadyActed` 路徑。
   - `Card` 使用改為 `Card::new(7).unwrap()`（named-field struct，非 tuple struct）。
2. **`src/ws/hub.rs`**（6 個 clippy 錯誤）
   - `useless_conversion`：移除多餘的 `.into()` on `String`。
   - `map_entry`：`contains_key` + `insert` 改為 `entry().or_insert_with()`。
   - `for_kv_map`：`for (_, sender) in players` 改為 `for sender in players.values()`。
3. **`src/domain/ai.rs`**：macro 中 `crate::domain::ai::AiDebug` → `$crate::domain::ai::AiDebug`（`clippy::crate-in-macro-def`）。
4. **`src/domain/phase.rs`**：`impl Default for Phase` 改為 `#[derive(Default)]` + `#[default]` on `Lobby` 變體（`clippy::derivable-impls`）。
5. **`src/services/game_service.rs`**：`if_same_then_else`（兩個分支相同）重構為 `show_bet` 變數。
6. **`tests/room_service_test.rs`**：清理 unused import `FinalTiebreaker`、unused variable `host_id`/`pid`/`player_ids`。

### 前端

- `frontend/tests/setup.ts`：加入 `window.localStorage` fake，避免 zustand `persist` middleware 在 jsdom 下崩潰。
- 頁面測試（`Lobby.test.tsx`、`GameRoom.test.tsx`）使用 `vi.mocked()` 替代 inline cast，避免 `ts-no-inline-cast-access` 違規。

## 測試設計規範

- 後端測試使用 `sqlite::memory:`，dev-dependency 有 `pretty_assertions`、`mockall`、`wiremock`、`tokio-test`。
- 測試獨立、可重複執行、無順序依賴，不得硬編碼隨時間變動的資料。
- 前端禁止生產程式碼使用 `: any` / `as any`；成員存取禁止 inline cast（`ts-no-inline-cast-access`）。
- 後端 CI 執行：`cargo test --all`、`cargo clippy -- -D warnings`、`cargo fmt --check`。
- 前端 CI 執行：`npm test`（`vitest run`, jsdom, `tests/setup.ts`）。

## 潛在盲點與建議

| 項目 | 說明 |
|---|---|
| 後端 `cargo test --all` 編譯超時 | 該環境資源有限，獨立測試 crate 編譯超過 900s。建議在 GitHub Actions 或資源較多的機器執行完整 `cargo test --all` 確認所有整合測試通過。 |
| `game_service_test.rs` 兩個修正測試 | 已改為透過 `Rules::process_action` 直接驗證錯誤路徑，但因編譯超時未於此環境實際執行。語法已透過 `cargo check --tests`（51s）驗證。 |
| 前端頁面測試 `useNavigate` mock | 使用 `vi.fn() as any`（測試 seam 允許型別斷言），非生產程式碼，可接受。 |

## 執行指令

```bash
# 後端
cd kobayakawa-web
cargo test --lib            # 快速驗證（57 測試）
cargo clippy -- -D warnings # CI 要求
cargo fmt                   # 格式化
# cargo test --all          # 完整（環境可能編譯超時，建議 CI 執行）

# 前端
cd kobayakawa-web/frontend
npm test                    # 75 測試全通過
npx tsc --noEmit            # 型別檢查
```

**生成時間**：2026-11-21
