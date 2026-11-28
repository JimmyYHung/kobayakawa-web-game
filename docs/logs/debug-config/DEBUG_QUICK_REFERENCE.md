# Debug Configuration - Quick Reference Card

## 📍 Configuration Files

| Component | Path | Purpose |
|-----------|------|---------|
| Backend | `debug.config.json` | Rust/Axum debug settings |
| Frontend | `frontend/public/debug.config.json` | React/TS debug settings |

## ⚙️ Configuration Structure

### Backend (`debug.config.json`)
```json
{
  "debug": {
    "enabled": false,              // Master switch
    "log_level": "info",           // trace/debug/info/warn/error
    "log_requests": false,         // HTTP request logging
    "log_database_queries": false, // SQL query logging
    "log_websocket_messages": false // WebSocket message logging
  }
}
```

### Frontend (`frontend/public/debug.config.json`)
```json
{
  "enabled": false,              // Master switch
  "log_api_calls": false,        // API call logging
  "log_state_changes": false,    // State change logging
  "log_websocket_events": false, // WebSocket event logging
  "show_dev_tools": false        // Show dev UI components
}
```

## 🔧 Quick Enable/Disable

### Enable Debug Mode
```bash
# Backend (Method 1: Edit JSON)
sed -i '' 's/"enabled": false/"enabled": true/' debug.config.json

# Backend (Method 2: Environment Variable)
export APP_DEBUG__ENABLED=true

# Frontend (Edit JSON)
sed -i '' 's/"enabled": false/"enabled": true/' frontend/public/debug.config.json
```

### Disable Debug Mode
```bash
# Backend
sed -i '' 's/"enabled": true/"enabled": false/' debug.config.json

# Frontend
sed -i '' 's/"enabled": true/"enabled": false/' frontend/public/debug.config.json
```

## 💻 Code Usage

### Backend (Rust)
```rust
// Access via AppConfig
if config.debug.enabled && config.debug.log_requests {
    tracing::debug!("Request: {:?}", request);
}
```

### Frontend (TypeScript)
```typescript
// Import utilities
import { debug, shouldLogApiCalls } from '@/config/debug';

// Use debug logger
debug.api('Fetching from', endpoint);
debug.state('State changed:', newState);
debug.ws('WebSocket event:', event);

// Conditional logic
if (shouldLogApiCalls()) {
  console.log('API details:', details);
}
```

## 🌐 Environment Variables (Backend Only)

```bash
# Override any setting
export APP_DEBUG__ENABLED=true
export APP_DEBUG__LOG_LEVEL=debug
export APP_DEBUG__LOG_REQUESTS=true
export APP_DEBUG__LOG_DATABASE_QUERIES=true
export APP_DEBUG__LOG_WEBSOCKET_MESSAGES=true
```

Add to `.env`:
```bash
APP_DEBUG__ENABLED=true
APP_DEBUG__LOG_REQUESTS=true
```

## 🔍 Debug Features

| Feature | Backend | Frontend | Description |
|---------|---------|----------|-------------|
| Master switch | `enabled` | `enabled` | Enable/disable all debug |
| HTTP requests | `log_requests` | `log_api_calls` | Log HTTP/API calls |
| Database | `log_database_queries` | - | Log SQL queries |
| State | - | `log_state_changes` | Log state management |
| WebSocket | `log_websocket_messages` | `log_websocket_events` | Log WS messages |
| Dev tools | - | `show_dev_tools` | Show debug UI |
| Log level | `log_level` | - | Set verbosity |

## 🎯 Common Scenarios

### Debug API Issues
```json
// Backend
{ "debug": { "enabled": true, "log_requests": true } }

// Frontend
{ "enabled": true, "log_api_calls": true }
```

### Debug Database Issues
```json
// Backend only
{ "debug": { "enabled": true, "log_database_queries": true } }
```

### Debug WebSocket Issues
```json
// Backend
{ "debug": { "enabled": true, "log_websocket_messages": true } }

// Frontend
{ "enabled": true, "log_websocket_events": true }
```

### Debug State Management
```json
// Frontend only
{ "enabled": true, "log_state_changes": true }
```

### Full Debug Mode
```json
// Backend
{
  "debug": {
    "enabled": true,
    "log_level": "debug",
    "log_requests": true,
    "log_database_queries": true,
    "log_websocket_messages": true
  }
}

// Frontend
{
  "enabled": true,
  "log_api_calls": true,
  "log_state_changes": true,
  "log_websocket_events": true,
  "show_dev_tools": true
}
```

## 🛡️ Production Checklist

- [ ] `enabled: false` in both configs
- [ ] No `APP_DEBUG__*` env vars set
- [ ] No debug endpoints exposed
- [ ] No sensitive data in logs
- [ ] `.local.json` files in `.gitignore`

## 🧪 Testing

```bash
# Test backend debug config
cargo run --example debug_usage

# Check current config
cat debug.config.json | grep enabled
cat frontend/public/debug.config.json | grep enabled

# View logs with debug enabled
tail -f server.log | grep DEBUG
```

## 📚 Documentation

| Document | Purpose |
|----------|---------|
| `DEBUG_CONFIG.md` | Full configuration guide |
| `INTEGRATION_EXAMPLE.md` | Code integration examples |
| `CHANGELOG_DEBUG_CONFIG.md` | Implementation summary |
| `DEBUG_CONFIG_CHECKLIST.md` | Implementation checklist |
| `examples/debug_usage.rs` | Runnable example |

## 🎓 Best Practices

1. ✅ Keep `enabled: false` by default
2. ✅ Enable only needed features
3. ✅ Use `.local.json` for personal settings
4. ✅ Never commit with debug enabled
5. ✅ Don't log sensitive data
6. ⚠️ Debug mode impacts performance

## 🆘 Troubleshooting

**Config not loading?**
- Check file exists: `ls debug.config.json`
- Check JSON syntax: `cat debug.config.json | jq .`
- Check file permissions

**Changes not taking effect?**
- Backend: Restart server
- Frontend: Hard reload (Ctrl+Shift+R)
- Check environment variables override

**Too many logs?**
- Disable unnecessary features
- Increase log level (error > warn > info)
- Use specific flags only

---

**TIP**: Print this for your desk reference! 📄
