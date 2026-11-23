# Debug Configuration Feature - Implementation Summary

## Overview

Added a comprehensive debug configuration system that allows developers to control debug information visibility for both frontend and backend components through JSON configuration files.

## Changes Made

### 1. Backend Configuration (`kobayakawa-web/`)

#### Files Created:
- **`debug.config.json`**: Main debug configuration file for backend
  - Controls backend debug features (logging, request tracking, DB queries, WebSocket messages)
  - Default: all debug features disabled

#### Files Modified:
- **`src/config.rs`**: 
  - Added `DebugConfig` struct with fields:
    - `enabled`: Master switch (default: false)
    - `log_level`: Logging verbosity (default: "info")
    - `log_requests`: HTTP request logging (default: false)
    - `log_database_queries`: SQL query logging (default: false)
    - `log_websocket_messages`: WebSocket message logging (default: false)
  - Updated `AppConfig::load()` to merge debug.config.json with environment variables
  - Added default values for all configuration fields
  - Environment variable override with `APP_DEBUG__*` prefix

- **`.env.example`**:
  - Added commented debug configuration examples
  - Documented environment variable override patterns

#### Files Created (Documentation):
- **`DEBUG_CONFIG.md`**: Comprehensive debug configuration guide
  - Configuration file structure
  - Usage examples (Rust code snippets)
  - Environment variable overrides
  - Best practices and security considerations
  - Local development override instructions

- **`examples/debug_usage.rs`**: 
  - Executable example demonstrating debug config usage
  - Shows conditional logging based on debug settings
  - Run with: `cargo run --example debug_usage`

### 2. Frontend Configuration (`kobayakawa-web/frontend/`)

#### Files Created:
- **`public/debug.config.json`**: Runtime-loaded debug configuration
  - `enabled`: Master switch (default: false)
  - `log_api_calls`: API call logging (default: false)
  - `log_state_changes`: State management logging (default: false)
  - `log_websocket_events`: WebSocket event logging (default: false)
  - `show_dev_tools`: Development tools visibility (default: false)

- **`src/config/debug.ts`**: Debug configuration module
  - `loadDebugConfig()`: Async config loader
  - `getDebugConfig()`: Config getter
  - Helper functions:
    - `isDebugEnabled()`
    - `shouldLogApiCalls()`
    - `shouldLogStateChanges()`
    - `shouldLogWebSocketEvents()`
    - `shouldShowDevTools()`
  - `debug` utility object with logging methods:
    - `debug.api()` - API call logging
    - `debug.state()` - State change logging
    - `debug.ws()` - WebSocket event logging
    - `debug.log()` - General debug logging

- **`src/config/index.ts`**: Re-exports debug configuration

### 3. Project-Wide Changes

#### Files Modified:
- **`.gitignore`**:
  - Added patterns to ignore local debug config overrides
  - `debug.config.local.json` (backend)
  - `kobayakawa-web/frontend/public/debug.config.local.json` (frontend)

- **`README.md`**:
  - Added "除錯模式設定" (Debug Mode Configuration) section
  - Quick start guide for enabling debug mode
  - Link to detailed DEBUG_CONFIG.md documentation

## Configuration Structure

### Backend (`debug.config.json`)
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

### Frontend (`frontend/public/debug.config.json`)
```json
{
  "enabled": false,
  "log_api_calls": false,
  "log_state_changes": false,
  "log_websocket_events": false,
  "show_dev_tools": false
}
```

## Usage Examples

### Backend (Rust)
```rust
use crate::config::AppConfig;

let config = AppConfig::load()?;

if config.debug.enabled && config.debug.log_requests {
    tracing::debug!("Processing request: {:?}", request);
}
```

### Frontend (TypeScript)
```typescript
import { debug, shouldLogApiCalls } from '@/config/debug';

// Using debug utilities
debug.api('Fetching data from', endpoint);
debug.state('State updated:', newState);

// Conditional logic
if (shouldLogApiCalls()) {
  console.log('API call details:', details);
}
```

## Environment Variable Override

Backend configuration can be overridden via environment variables:

```bash
# Enable all debug features
export APP_DEBUG__ENABLED=true
export APP_DEBUG__LOG_LEVEL=debug
export APP_DEBUG__LOG_REQUESTS=true
export APP_DEBUG__LOG_DATABASE_QUERIES=true
export APP_DEBUG__LOG_WEBSOCKET_MESSAGES=true
```

Or in `.env` file:
```env
APP_DEBUG__ENABLED=true
APP_DEBUG__LOG_REQUESTS=true
```

## Security Considerations

1. **Default State**: All debug features are **disabled by default** (enabled: false)
2. **Production Safety**: Never commit with debug enabled
3. **Sensitive Data**: Avoid logging passwords, tokens, or sensitive user data
4. **Performance**: Debug logging can impact performance
5. **Local Overrides**: Use `.local.json` files (git-ignored) for personal settings

## Testing

### Verification Steps:
1. ✅ Backend compiles successfully with new DebugConfig
2. ✅ Configuration loads from JSON file
3. ✅ Configuration merges with environment variables
4. ✅ Default values work when config file is missing
5. ✅ Example program runs and displays configuration correctly

### Test Command:
```bash
# Run debug configuration example
cargo run --example debug_usage

# With debug enabled in debug.config.json, output shows:
# ✓ Request logging is enabled
# ✓ Detailed logging enabled (trace/debug level)
# ✓ Database query logging is enabled
# ✓ WebSocket message logging is enabled
```

## Migration Guide

### For Existing Code:

**Backend**: Access debug settings through `AppConfig`:
```rust
// In route handlers or services
if config.debug.enabled && config.debug.log_requests {
    tracing::debug!("Request details: {:?}", details);
}
```

**Frontend**: Import and use debug utilities:
```typescript
// In App.tsx or main entry
import { loadDebugConfig } from '@/config/debug';

useEffect(() => {
  loadDebugConfig();
}, []);

// In components or services
import { debug } from '@/config/debug';
debug.api('Making API call to', endpoint);
```

## Future Enhancements

Potential improvements:
- [ ] Runtime debug config reload (hot reload)
- [ ] Per-module debug level control
- [ ] Debug UI panel showing current configuration
- [ ] Performance metrics when debug is enabled
- [ ] Remote debug configuration (admin panel)
- [ ] Debug log export functionality

## References

- Main Documentation: [`DEBUG_CONFIG.md`](DEBUG_CONFIG.md)
- Example Usage: [`examples/debug_usage.rs`](examples/debug_usage.rs)
- Configuration File: [`debug.config.json`](debug.config.json)
- Frontend Config: [`frontend/public/debug.config.json`](frontend/public/debug.config.json)

---

**Version**: 1.0.0  
**Date**: 2024-11-24  
**Status**: ✅ Implemented and Verified
