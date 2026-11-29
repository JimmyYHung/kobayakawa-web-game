# 開發指南

## 前置需求

| 工具 | 版本 | 用途 |
|---|---|---|
| Rust | 2021 edition（建議 stable） | 後端建置與測試 |
| cargo | 隨 Rust 安裝 | 依賴管理、建置、測試 |
| Node.js | 20+ | 前端建置與測試 |
| npm | 隨 Node.js 安裝 | 前端套件管理 |
| sqlite3 | 命令列工具 | SQLite 資料庫檢查（選用） |

## 專案腳本

### 後端（`backend/`）

| 指令 | 用途 |
|---|---|
| `cargo run` | 啟動後端伺服器（預設埠 3000） |
| `cargo check` | 型別檢查，不產出二進位檔 |
| `cargo build --release` | 建置發布二進位檔 |
| `cargo test --lib` | 執行後端單元測試（inline tests） |
| `cargo test --all` | 執行所有測試（含 `tests/` 整合測試 crate） |
| `cargo clippy -- -D warnings` | 靜態分析，警告視為錯誤（CI 要求） |
| `cargo fmt` | 格式化程式碼 |
| `cargo fmt --check` | 檢查格式是否符合規範 |
| `sqlx migrate run` | 執行資料庫遷移 |

### 遊戲前端（`kobayakawa-web/frontend/`）

| 指令 | 用途 |
|---|---|
| `npm ci` | 安裝依賴（CI 用） |
| `npm run dev` | 啟動 Vite 開發伺服器（預設 `http://localhost:5173`） |
| `npm run build` | `tsc` 型別檢查後 `vite build`（輸出至 `../static`） |
| `npm run preview` | 預覽打包結果 |
| `npm test` | 執行 Vitest 測試（jsdom） |
| `npx tsc --noEmit` | TypeScript 型別檢查 |

### 遊戲大廳（`portal/`）

| 指令 | 用途 |
|---|---|
| `npm ci` | 安裝依賴 |
| `npm run dev` | 啟動 Vite 開發伺服器（預設 `http://localhost:5174`） |
| `npm run build` | `tsc` 型別檢查後 `vite build` |
| `npm test` | 執行 Vitest 測試（jsdom） |

## 程式碼規範

| 項目 | 規範 | 來源 |
|---|---|---|
| Rust 格式 | `cargo fmt`，CI 執行 `cargo fmt --check` | `.github/workflows/ci.yml` |
| Rust 靜態分析 | `cargo clippy -- -D warnings`，警告視為錯誤 | `.github/workflows/ci.yml` |
| TypeScript | `npx tsc --noEmit`，exit code 0 | CI（frontend / portal） |
| 前端程式碼 | 禁止生產程式碼使用 `: any` / `as any`；成員存取禁止 inline cast | `docs/testing.md` |
| 測試獨立性 | 後端測試使用 `sqlite::memory:`，獨立、可重複、無順序依賴 | `docs/testing.md` |

## 開發／測試流程圖

這張圖回答：從修改程式碼到合併，本地與 CI 的實際流程是什麼？

```mermaid
flowchart LR
    code["修改程式碼"]
    fmt["cargo fmt / Prettier"]
    lint["cargo clippy / ESLint"]
    test["本地測試（cargo test / npm test）"]
    commit["git commit"]
    ci["CI（GitHub Actions）"]
    merge["合併至 main / develop"]

    code --> fmt --> lint --> test
    test -->|通過| commit --> ci
    test -->|失敗| code
    ci -->|通過| merge
    ci -->|失敗| code
```

**讀圖重點**：本地先跑格式化與靜態分析，再執行後端 `cargo test --lib` 與前端 `npm test`；通過後才 commit，GitHub Actions 接著跑完整 `cargo test --all`、`clippy`、`fmt`、前端與 portal 型別檢查與建置，CI 通過後才合併。

## 本地測試流程

1. 後端：`cd backend && cargo test --lib`（快速驗證 inline tests）。
2. 後端完整：`cargo test --all`（建議在 CI 或資源較多機器執行，編譯較慢）。
3. 遊戲前端：`cd kobayakawa-web/frontend && npm test`（Vitest，7 檔 67 測試）。
4. 遊戲大廳：`cd portal && npm test`（Vitest）。
5. 型別檢查：前端與 portal 各自 `npx tsc --noEmit`。
6. 格式與 lint：後端 `cargo fmt --check`、`cargo clippy -- -D warnings`。

## 除錯技巧

- 後端記錄：透過 `RUST_LOG` 環境變數控制層級，預設 `info,tower_http=debug`；輸出為 JSON 格式（`backend/src/main.rs`）。除錯模式可由 `APP_DEBUG__*`（覆寫 `debug.config.json`）控制。
- HTTP 請求 ID：每個請求自動插入 `x-request-id` 標頭，方便追蹤（`backend/src/main.rs` `add_request_id` 中介軟體）。
- WebSocket 訊息：`ClientMessage` / `ServerMessage` 以 `serde` `tag = "type"` 序列化，可在瀏覽器開發人員工具的 Network 面板查看 WebSocket 框架內容（`backend/src/core/ws/message.rs`）。
- SQLite 檢查：使用 `sqlite3 kobayakawa.db` 查詢 `rooms`、`players`、`games`、`game_events` 表（`backend/migrations/0001_init.sql`）。

## 分支與 PR 流程

Repo 以 GitHub Actions CI 守護 `main` 與 `develop` 分支；`push` 與 `pull_request` 皆觸發 backend、frontend、portal 作業（`.github/workflows/ci.yml`）。

## 如何維護本文件站

本站以 VitePress 建置，獨立於專案根目錄工具鏈，僅位於 `docs/`。

```bash
# 安裝（僅首次）
cd docs
npm install

# 本地預覽（預設 http://localhost:5173）
npm run docs:dev

# 靜態打包（輸出至 docs/.vitepress/dist）
npm run docs:build

# 預覽打包結果
npm run docs:preview
```

新增頁面時：
1. 在 `docs/` 建立 `.md` 檔，章節標題使用 `##` / `###`（站點右側大綱會抓取這兩層）。
2. Mermaid 圖以 ```` ```mermaid ```` 區塊寫入，單張圖控制在約 15 個節點內，超過就拆成多張。
3. 更新 `docs/.vitepress/config.mts` 的 `nav` 與 `sidebar`，加入新頁面連結。
4. 文件間連結使用相對 `.md` 路徑（例如 `./architecture.md`），VitePress 會自動轉成站內連結。

> **前端代理**：`kobayakawa-web/frontend/vite.config.ts` 已設定 `/api` → `http://localhost:3000`、`/ws` → `ws://localhost:3000`（`ws: true`），開發模式前端可直接與後端溝通；`build.outDir` 為 `../static`（前端打包輸出至後端 `static/` 由 Axum 提供）。