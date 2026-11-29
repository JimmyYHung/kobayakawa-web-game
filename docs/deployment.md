# 部署指南

## 環境需求

| 項目 | 版本 / 規格 | 來源 |
|---|---|---|
| 後端執行階段 | Rust 1.78+（Dockerfile 使用 `rust:1.78-slim`） | `backend/Dockerfile` |
| 前端建置 | Node.js 20+（Dockerfile 使用 `node:20-alpine`） | `backend/Dockerfile` |
| 資料庫 | SQLite（預設單檔），可切換 PostgreSQL | `backend/src/core/config.rs`、`backend/.env.example` |
| 作業系統 | Linux（執行階段使用 `debian:bookworm-slim`） | `backend/Dockerfile` |
| 對外埠 | 3000（HTTP + WebSocket） | `backend/docker-compose.yml`、`backend/Dockerfile` |

## 設定與環境變數

所有組態皆可透過 `APP_*` 前綴環境變數覆蓋（`config.rs` 使用 `config` crate 的 `Environment::with_prefix("APP")`）。

| 環境變數 | 必填 | 預設值 | 說明 |
|---|---|---|---|
| `APP_SERVER__HOST` | 否 | `0.0.0.0` | 伺服器綁定位址 |
| `APP_SERVER__PORT` | 否 | `3000` | 伺服器埠 |
| `APP_SERVER__WORKERS` | 否 | 未設定 | 工作者數量 |
| `APP_DATABASE__URL` | 否 | `sqlite:kobayakawa.db` | 資料庫連線字串 |
| `APP_DATABASE__MAX_CONNECTIONS` | 否 | `10` | 連線池上限 |
| `DATABASE_URL` | 否 | `sqlite:kobayakawa.db` | sqlx-cli 讀取，與 `APP_DATABASE__URL` 對應 |
| `APP_CORS__ALLOWED_ORIGINS` | 否 | `["http://localhost:5173","http://localhost:3000"]` | CORS 允許來源 |
| `APP_CORS__ALLOWED_METHODS` | 否 | `GET,POST,PUT,DELETE,OPTIONS` | CORS 允許方法 |
| `APP_CORS__ALLOWED_HEADERS` | 否 | `["*"]` | CORS 允標頭 |
| `APP_CORS__ALLOW_CREDENTIALS` | 否 | `true` | CORS 憑證 |
| `APP_RATE_LIMIT__REQUESTS_PER_SECOND` | 否 | `100` | 速率限制（每秒請求數） |
| `APP_RATE_LIMIT__BURST` | 否 | `200` | 速率限制突發上限 |
| `APP_DEBUG__ENABLED` | 否 | `false` | 除錯模式（覆寫 `debug.config.json`） |
| `RUST_LOG` | 否 | `info,tower_http=debug` | 記錄層級 |

**來源**：`backend/src/core/config.rs`、`backend/.env.example`。

## Docker Compose

Repo 現有 `backend/docker-compose.yml` 定義 `app` 服務，以 `sqlite:/app/data/kobayakawa.db` 作為預設資料庫，並啟用健康檢查。build context 為 repo 根目錄（`context: ..`），dockerfile 為 `backend/Dockerfile`。

```yaml
version: '3.8'

services:
  app:
    build:
      context: ..
      dockerfile: backend/Dockerfile
    ports:
      - "3000:3000"
    volumes:
      - kobayakawa-data:/app/data
    environment:
      - APP_DATABASE__URL=sqlite:/app/data/kobayakawa.db
      - APP_SERVER__HOST=0.0.0.0
      - APP_SERVER__PORT=3000
      - RUST_LOG=info,tower_http=debug
    restart: unless-stopped
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3000/healthz"]
      interval: 30s
      timeout: 5s
      retries: 3
      start_period: 10s

volumes:
  kobayakawa-data:

  # PostgreSQL 替代方案（註解中，啟用時取消註解）
  # postgres:
  #   image: postgres:16-alpine
  #   ...
```

**來源**：`backend/docker-compose.yml`。

## 部署架構圖

這張圖回答：以 Docker Compose 部署時，容器、埠、資料卷與健康檢查如何佈署？

```mermaid
flowchart TB
    client(["玩家 / 瀏覽器"])
    subgraph host["Docker Host"]
        subgraph net["Docker 網路（預設 bridge）"]
            app["app 容器<br/>kobayakawa-web<br/>埠 3000"]
            db_data[("kobayakawa-data 卷<br/>/app/data<br/>SQLite 單檔")]
        end
    end
    client <-->|HTTP / WebSocket :3000| app
    app -->|讀寫| db_data
    app -.->|健康檢查<br/>curl /healthz| host
```

**讀圖重點**：`app` 容器對外開放埠 3000，SQLite 資料庫以 Docker 卷 `kobayakawa-data` 持久化於 `/app/data`。健康檢查每 30 秒呼叫 `/healthz`，連續失敗 3 次則視為不健康。PostgreSQL 為註解中的替代方案，未在預設 Compose 中啟動。

## 部署步驟

```bash
cd backend

# 1. 以 Docker Compose 啟動（建議）
docker compose up -d --build

# 2. 確認健康
curl -f http://localhost:3000/healthz

# 3. 觀看記錄
docker compose logs -f app

# 4. 停止
docker compose down
```

```bash
# 或直接以 cargo 本地執行（開發用）
cd backend
cargo run
```

## 健康檢查與維運

- 存活：`GET /healthz`，回傳 JSON 狀態 `ok`。
- 就緒：`GET /readyz`，回傳 JSON 狀態 `ready`。
- Docker 健康檢查：`curl -f http://localhost:3000/healthz`，間隔 30 秒，逾時 5 秒，重試 3 次（`backend/docker-compose.yml`）。
- 資料庫備份：備份 `kobayakawa-data` 卷或 `kobayakawa.db` 單檔即可。
- 升級與回滾：重新建置 Docker 映像並 `docker compose up -d`；回滾則切換至舊版映像 tag。

## CI/CD

GitHub Actions 工作流 `.github/workflows/ci.yml` 包含五個作業：

1. **backend**：`cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test --all`、`cargo build --release`，並以 sqlx-cli 執行遷移。
2. **frontend**：`npm ci`、`npx tsc --noEmit`、`npm test`（Vitest）、`npm run build`。
3. **portal**：`npm ci`、`npx tsc --noEmit`、`npm test`（Vitest）、`npm run build`。
4. **docker**：建置 Docker 映像並啟動容器驗證 `/healthz`（僅 main 分支 push）。
5. **integration**：以 `docker compose up -d` 啟動服務，呼叫 `/api/rooms` 做整合驗證，結束後 `docker compose down -v`。

**來源**：`.github/workflows/ci.yml`。

## 常見問題

| 問題 | 處理方式 |
|---|---|
| `/healthz` 回 500 | 資料庫未初始化，確認 migrations 已執行（`sqlx migrate run` 或容器啟動自動執行）。 |
| WebSocket 無法連線 | 確認前端來源在 `APP_CORS__ALLOWED_ORIGINS` 內（預設允許 `http://localhost:5173`）。 |
| 資料庫鎖定 | SQLite 單寫入點，高並發下可能鎖定；可調高 `APP_DATABASE__MAX_CONNECTIONS` 或切換 PostgreSQL。 |