# Kobayakawa Web 技術文件站

## 一句話定位

Kobayakawa Web 是一套 3–6 人即時紙牌對戰遊戲的後端服務（Rust + Axum），以 WebSocket 進行遊戲狀態同步，SQLite 作為預設儲存，並附帶 React + Vite 前端。本站說明系統架構、API 規格、部署方式與開發流程。

## 架構亮點

- **後端**：Axum 0.7 + Tokio，HTTP REST 與 WebSocket 共用同一個 Router（`kobayakawa-web/src/main.rs`）。
- **即時同步**：`WsHub` 以 `broadcast` + `mpsc` 維護每個房間的玩家連線，伺服器端過濾私人手牌資訊（`kobayakawa-web/src/ws/hub.rs`、`ws/message.rs`）。
- **階段狀態機**：Lobby → Setup → Action → Betting → Reveal → Resolution → RoundEnd → Finished（`kobayakawa-web/src/domain/phase.rs`）。
- **兩步驟動作**：DrawAndDiscard 先抽牌（server 回牌給行動者），再決定 Keep Hand / Keep Drawn（`kobayakawa-web/src/domain/action.rs`）。
- **儲存**：SQLite 經 SQLx，四表 rooms / players / games / game_events，migrations 版本控制（`kobayakawa-web/migrations/`）。
- **組態**：`APP_*` 環境變數前綴，預設埠 3000，支援 SQLite 與 PostgreSQL（`kobayakawa-web/src/config.rs`、`.env.example`）。

## 技術棧

| 層級 | 技術 | 版本 / 來源 |
|---|---|---|
| 後端語言 | Rust | 2021 edition，`kobayakawa-web/Cargo.toml` |
| Web 框架 | Axum | 0.7，`kobayakawa-web/Cargo.toml` |
| 非同步執行階段 | Tokio | 1.38，`kobayakawa-web/Cargo.toml` |
| 資料庫 | SQLx (SQLite) | 0.8，`kobayakawa-web/Cargo.toml` |
| 序列化 | Serde | 1.0，`kobayakawa-web/Cargo.toml` |
| 前端 | React + Vite + Zustand | React 18.2 / Vite 5 / Zustand 4.4，`kobayakawa-web/frontend/package.json` |
| 即時通訊 | socket.io-client | 4.7.2，`kobayakawa-web/frontend/package.json` |
| 容器 | Docker Compose | version 3.8，`kobayakawa-web/docker-compose.yml` |

## System Context 圖

這張圖回答：使用者與外部系統如何與本系統互動，系統邊界內包含哪些容器？

```mermaid
flowchart LR
    user(["玩家 / 瀏覽器"])
    subgraph sys["Kobayakawa Web 系統（埠 3000）"]
        web["前端（React + Vite）<br/>kobayakawa-web/frontend/"]
        api["後端 API + WebSocket<br/>kobayakawa-web/src/"]
        db[("SQLite 資料庫<br/>kobayakawa.db")]
    end
    user <-->|HTTP / WebSocket| web
    web <-->|WebSocket / REST| api
    api -->|讀寫| db
```

**讀圖重點**：`user` 透過瀏覽器存取前端，前端以 HTTP REST 與 WebSocket 與後端溝通；後端將持久化資料寫入 SQLite。伺服器只對每個 WebSocket 連線廣播該玩家可見的公開狀態，私人手牌不會洩漏給其他玩家。

## 文件導覽

| 文件 | 回答什麼問題 |
|---|---|
| [架構設計](./architecture.md) | 模組如何劃分、誰依賴誰、資料怎麼流動、階段如何轉換 |
| [API / 元件](./api.md) | HTTP 端點、WebSocket 訊息、請求／回應規格、錯誤碼 |
| [部署指南](./deployment.md) | 環境變數、Docker Compose、部署步驟、健康檢查 |
| [開發指南](./development.md) | 本地開發流程、程式碼規範、測試指令 |
| [測試執行摘要](./testing.md) | 後端與前端測試盤點、驗證結果、已知盲點 |

## Quick start

```bash
# 後端
cd kobayakawa-web
cargo run        # 預設監聽 http://0.0.0.0:3000
curl http://localhost:3000/healthz

# 前端（另一個終端）
cd kobayakawa-web/frontend
npm ci
npm run dev      # 預設 http://localhost:5173
```

> ⚠️ 待確認：前端 Vite dev server 的代理目標（是否指向 `http://localhost:3000`）需在 `vite.config.ts` 中確認；目前文件以 `.env.example` 的 CORS 允許來源 `http://localhost:5173` 為依據。

---

> 本站僅記錄 `kobayakawa-web/` 與 `kobayakawa-web/frontend/` 的技術內容，不包含 `docs/` 以外的專案設定變更。
