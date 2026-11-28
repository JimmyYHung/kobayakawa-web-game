# 如何完全關閉 Debug Information

本指南說明如何確保前後端都不顯示 Debug Information（預設狀態）。

## 問題診斷

如果你看到 Debug 訊息，可能來自以下來源：

### 後端 Debug 訊息來源
1. ✅ **Debug Config** - `debug.config.json` 中的設定
2. ✅ **環境變數** - `.env` 中的 `APP_DEBUG__*` 設定
3. ⚠️ **RUST_LOG** - `.env` 中的 `RUST_LOG` 環境變數（獨立系統）
4. ⚠️ **Tower HTTP** - Axum 框架的 HTTP 層日誌

### 前端 Debug 訊息來源
1. ✅ **Debug Config** - `frontend/public/debug.config.json` 中的設定
2. ⚠️ **開發模式** - Vite 開發伺服器的 console 輸出
3. ⚠️ **React DevTools** - 瀏覽器擴充套件
4. ⚠️ **瀏覽器 Console** - 程式碼中的 console.log

---

## ✅ 完整關閉步驟

### 1. 後端設定

#### 步驟 1.1：檢查 `debug.config.json`
```bash
cat debug.config.json
```

**應該顯示**：
```json
{
  "debug": {
    "enabled": false,
    "log_level": "info",
    "log_requests": false,
    "log_database_queries": false,
    "log_websocket_messages": false
  }
}
```

如果不是，執行：
```bash
cat > debug.config.json << 'EOF'
{
  "debug": {
    "enabled": false,
    "log_level": "info",
    "log_requests": false,
    "log_database_queries": false,
    "log_websocket_messages": false
  }
}
EOF
```

#### 步驟 1.2：檢查 `.env` 檔案

找到這幾行：
```bash
# Logging (should match debug config settings)
RUST_LOG=warn

# Debug Configuration (overrides debug.config.json)
# APP_DEBUG__ENABLED=true
```

**確認**：
- ✅ `RUST_LOG=warn` （只顯示警告和錯誤）
- ✅ 所有 `APP_DEBUG__*` 都被註解（前面有 `#`）

**如果需要修改**，編輯 `.env`：
```bash
# 將 RUST_LOG 改為 warn
sed -i '' 's/^RUST_LOG=.*/RUST_LOG=warn/' .env

# 註解掉所有 APP_DEBUG__ 設定
sed -i '' 's/^APP_DEBUG__/#APP_DEBUG__/' .env
```

#### 步驟 1.3：重啟後端伺服器
```bash
# 停止當前伺服器（Ctrl+C）

# 重新啟動
cargo run

# 或使用 Docker
docker compose restart
```

### 2. 前端設定

#### 步驟 2.1：檢查 `frontend/public/debug.config.json`
```bash
cat frontend/public/debug.config.json
```

**應該顯示**：
```json
{
  "enabled": false,
  "log_api_calls": false,
  "log_state_changes": false,
  "log_websocket_events": false,
  "show_dev_tools": false
}
```

如果不是，執行：
```bash
cat > frontend/public/debug.config.json << 'EOF'
{
  "enabled": false,
  "log_api_calls": false,
  "log_state_changes": false,
  "log_websocket_events": false,
  "show_dev_tools": false
}
EOF
```

#### 步驟 2.2：清除瀏覽器快取
1. 開啟瀏覽器開發者工具（F12）
2. 右鍵點擊重新整理按鈕
3. 選擇「清除快取並重新整理」（Clear cache and hard reload）

#### 步驟 2.3：確認沒有其他 console.log

檢查你的前端程式碼，移除不必要的 `console.log()`。

---

## 🔍 驗證 Debug 已關閉

### 後端驗證

啟動伺服器後，你應該看到：
```
{"timestamp":"...","level":"INFO","message":"Configuration loaded (debug: false)"}
{"timestamp":"...","level":"INFO","message":"Database connected: sqlite:kobayakawa.db"}
{"timestamp":"...","level":"INFO","message":"Migrations completed"}
{"timestamp":"...","level":"INFO","message":"Starting server on 0.0.0.0:3000"}
```

**不應該看到**：
- ❌ `DEBUG` 級別的訊息
- ❌ HTTP 請求詳細資訊（`tower_http=debug` 的輸出）
- ❌ 資料庫查詢 SQL

### 前端驗證

開啟瀏覽器 Console（F12），你應該看到：
```
Debug configuration loaded: { enabled: false, ... }
```

**不應該看到**：
- ❌ `[API]` 開頭的訊息
- ❌ `[STATE]` 開頭的訊息
- ❌ `[WS]` 開頭的訊息
- ❌ `[DEBUG]` 開頭的訊息

---

## 🐛 仍然看到 Debug 訊息？

### 檢查清單

#### 後端
```bash
# 1. 確認 debug.config.json
grep -A 10 '"debug"' debug.config.json

# 2. 確認 .env
grep RUST_LOG .env
grep APP_DEBUG .env

# 3. 確認環境變數（執行中的程序）
ps aux | grep kobayakawa | head -1

# 4. 重啟伺服器
pkill -f kobayakawa-web
cargo run
```

#### 前端
```bash
# 1. 確認 debug.config.json
cat frontend/public/debug.config.json

# 2. 清除 npm 快取
cd frontend
rm -rf node_modules/.vite
npm run dev

# 3. 清除瀏覽器快取
# 在瀏覽器中按 Ctrl+Shift+Delete
```

### 開發模式 vs 生產模式

**開發模式**（`npm run dev` 或 `cargo run`）：
- 可能會看到一些框架層級的訊息
- Vite HMR (Hot Module Replacement) 訊息
- 這些是正常的開發工具輸出

**生產模式**（`npm run build` + `cargo build --release`）：
- 完全乾淨的輸出
- 只有錯誤和警告

---

## 📝 快速命令參考

### 完全關閉所有 Debug（一鍵執行）

```bash
# 後端
cat > debug.config.json << 'EOF'
{
  "debug": {
    "enabled": false,
    "log_level": "info",
    "log_requests": false,
    "log_database_queries": false,
    "log_websocket_messages": false
  }
}
EOF

# 修改 .env
sed -i '' 's/^RUST_LOG=.*/RUST_LOG=warn/' .env
sed -i '' 's/^APP_DEBUG__/#APP_DEBUG__/' .env

# 前端
cat > frontend/public/debug.config.json << 'EOF'
{
  "enabled": false,
  "log_api_calls": false,
  "log_state_changes": false,
  "log_websocket_events": false,
  "show_dev_tools": false
}
EOF

# 重啟
docker compose restart
# 或
cargo run &
cd frontend && npm run dev
```

### 開啟 Debug（開發用）

```bash
# 後端
sed -i '' 's/"enabled": false/"enabled": true/' debug.config.json
sed -i '' 's/^RUST_LOG=warn/RUST_LOG=debug,tower_http=debug/' .env

# 前端
sed -i '' 's/"enabled": false/"enabled": true/' frontend/public/debug.config.json

# 重啟服務
```

---

## 🎯 總結

預設狀態（**Debug Hidden**）需要：

| 項目 | 設定值 | 位置 |
|------|--------|------|
| Backend debug.enabled | `false` | `debug.config.json` |
| Frontend enabled | `false` | `frontend/public/debug.config.json` |
| RUST_LOG | `warn` | `.env` |
| APP_DEBUG__* | 全部註解 | `.env` |

遵循這些設定，前後端都不會顯示 Debug Information。

---

**相關文件**：
- 完整設定指南：[DEBUG_CONFIG.md](../debug-config/DEBUG_CONFIG.md)
- 快速參考：[DEBUG_QUICK_REFERENCE.md](../debug-config/DEBUG_QUICK_REFERENCE.md)
- 整合範例：[INTEGRATION_EXAMPLE.md](../debug-config/INTEGRATION_EXAMPLE.md)
