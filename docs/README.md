# Kobayakawa Web 技術文件站

## 一句話定位

Kobayakawa Web 是一套 3–6 人即時紙牌對戰遊戲的後端服務（Rust + Axum），以 WebSocket 進行遊戲狀態同步，SQLite 作為預設儲存，並附帶 React + Vite 遊戲前端與遊戲大廳 Portal。本站說明系統架構、API 規格、部署方式與開發流程。

## 架構亮點

- **後端**：Axum 0.7 + Tokio，HTTP REST 與 WebSocket 共用同一個 Router（`backend/src/main.rs`）；crate 以 `core`（共用）與 `games::kobayakawa`（遊戲）雙層組織（`backend/src/lib.rs`）。
- **即時同步**：`WsHub` 以 `broadcast` + `mpsc` 維護每個房間的玩家連線，伺服器端過濾私人手牌資訊（`backend/src/core/ws/hub.rs`、`backend/src/core/ws/message.rs`）。
- **階段狀態機**：Lobby → Setup → Action → Betting → Reveal → Resolution → RoundEnd → Finished（`backend/src/games/kobayakawa/domain/phase.rs`）。
- **兩步驟動作**：DrawAndDiscard 先抽牌（server 回牌給行動者），再決定 Keep Hand / Keep Drawn（`backend/src/games/kobayakawa/domain/action.rs`）。
- **儲存**：SQLite 經 SQLx，四表 rooms / players / games / game_events，migrations 版本控制（`backend/migrations/`）。
- **組態**：`APP_*` 環境變數前綴，預設埠 3000，支援 SQLite 與 PostgreSQL（`backend/src/core/config.rs`、`backend/.env.example`）。

## 技術棧

| 層級 | 技術 | 版本 / 來源 |
|---|---|---|
| 後端語言 | Rust | 2021 edition，`backend/Cargo.toml` |
| Web 框架 | Axum | 0.7，`backend/Cargo.toml` |
| 非同步執行階段 | Tokio | 1.38，`backend/Cargo.toml` |
| 資料庫 | SQLx (SQLite) | 0.8，`backend/Cargo.toml` |
| 序列化 | Serde | 1.0，`backend/Cargo.toml` |
| 遊戲前端 | React + Vite + Zustand | React 18.2 / Vite 5 / Zustand 4.4，`kobayakawa-web/frontend/package.json` |
| 遊戲大廳 | React + Vite | React 18.2 / Vite 5，`portal/package.json` |
| 即時通訊 | socket.io-client | 4.7.2，`kobayakawa-web/frontend/package.json` |
| 容器 | Docker Compose | version 3.8，`backend/docker-compose.yml` |

## System Context 圖

這張圖回答：使用者與外部系統如何與本系統互動，系統邊界內包含哪些容器？

```mermaid
flowchart LR
    user(["玩家 / 瀏覽器"])
    subgraph sys["Kobayakawa Web 系統（埠 3000）"]
        portal["遊戲大廳 Portal<br/>portal/"]
        web["遊戲前端（React + Vite）<br/>kobayakawa-web/frontend/"]
        api["後端 API + WebSocket<br/>backend/src/"]
        db[("SQLite 資料庫<br/>kobayakawa.db")]
    end
    user <-->|HTTP| portal
    portal -->|跳轉| web
    web <-->|WebSocket / REST| api
    api -->|讀寫| db
```

**讀圖重點**：`user` 透過瀏覽器先進入遊戲大廳 Portal，選擇遊戲後跳轉至遊戲前端；前端以 HTTP REST 與 WebSocket 與後端溝通；後端將持久化資料寫入 SQLite。伺服器只對每個 WebSocket 連線廣播該玩家可見的公開狀態，私人手牌不會洩漏給其他玩家。

## 文件導覽

| 文件 | 回答什麼問題 |
|---|---|
| [架構設計](./architecture.md) | 模組如何劃分、誰依賴誰、資料怎麼流動、階段如何轉換 |
| [API / 元件](./api.md) | HTTP 端點、WebSocket 訊息、請求／回應規格、錯誤碼 |
| [部署指南](./deployment.md) | 環境變數、Docker Compose、部署步驟、健康檢查 |
| [開發指南](./development.md) | 本地開發流程、程式碼規範、測試指令 |
| [測試執行摘要](./testing.md) | 後端與前端測試盤點、驗證結果、已知盲點 |
| [開發日誌](./logs/README.md) | 依主題歸納的除錯／修復／測試記錄（bugfix、debug-config、debug-disable、testing-guides） |

## Quick start

```bash
# 後端
cd backend
cargo run        # 預設監聽 http://0.0.0.0:3000
curl http://localhost:3000/healthz

# 遊戲前端（另一個終端）
cd kobayakawa-web/frontend
npm ci
npm run dev      # 預設 http://localhost:5173

# 遊戲大廳（另一個終端）
cd portal
npm ci
npm run dev      # 預設 http://localhost:5174
```

## 文件站指令

本文件站以 VitePress 建置，獨立於專案根目錄工具鏈，所有依賴與產物都在 `docs/` 內。

```bash
# 安裝（僅首次；於 docs/ 內）
cd docs
npm install

# 本地預覽（預設 http://localhost:5173）
npm run docs:dev

# 靜態打包（輸出至 docs/.vitepress/dist）
npm run docs:build

# 預覽打包結果
npm run docs:preview
```

從專案根目錄執行（`--prefix` 指向 docs）：

```bash
npm --prefix docs install
npm --prefix docs run docs:dev
npm --prefix docs run docs:build
```

## 驗證

修改文件或圖表後，依序執行三道檢查：

```bash
# 1. Mermaid 靜態檢查（0 error / 0 warning 為通過）
python3 <skill_dir>/scripts/check_mermaid.py ./docs

# 2. 建置（VitePress 預設會因站內死連結而失敗）
cd docs && npm run docs:build

# 3. 啟動 dev server 並確認可回應，再關閉
npm run docs:dev        # 另開終端：curl -s -o /dev/null -w '%{http_code}' http://localhost:5173/
kill $(lsof -ti :5173)  # 結束 dev server（勿用 pkill -f，以免誤殺 shell）
```

> 靜態檢查與 build 通過不代表圖表在瀏覽器實際渲染；需要完整驗證時，於 `docs:dev` 開頁面目視確認，或以 mermaid-cli 逐張渲染。

## 維護約定

- 新增頁面：在 `docs/` 建立 `.md`，章節用 `##`／`###`（右側大綱抓這兩層），Mermaid 以 ```` ```mermaid ```` 區塊撰寫，單張圖約 15 個節點內。
- 新增頁面後同步更新 `.vitepress/config.mts` 的 `nav` 與 `sidebar`。
- 開發日誌（除錯／修復／測試記錄）放在 `docs/logs/<主題>/`，並在 sidebar「開發日誌」分組加入連結。
- 文件間連結用相對 `.md` 路徑；跨目錄用 `../<dir>/<file>.md`，指向 repo 外部檔案時改為純文字避免死連結。

> **前端代理**：`kobayakawa-web/frontend/vite.config.ts` 已設定 dev server 代理 `/api` → `http://localhost:3000`、`/ws` → `ws://localhost:3000`（`ws: true`），前端在開發模式可直接呼叫後端。

---

> 本站僅記錄 `backend/`、`kobayakawa-web/frontend/` 與 `portal/` 的技術內容，不包含 `docs/` 以外的專案設定變更。