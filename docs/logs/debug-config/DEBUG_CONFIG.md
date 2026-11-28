# Debug Configuration

## Overview

The debug configuration system allows you to control debug logging and development tools for both the backend (Rust) and frontend (TypeScript/React) applications.

## Configuration Files

### Backend: `debug.config.json`

Located at the project root (`kobayakawa-web/debug.config.json`), this file controls backend debug settings.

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

### Frontend: `frontend/public/debug.config.json`

Located in the frontend public directory, this file is loaded at runtime by the frontend application.

```json
{
  "enabled": false,
  "log_api_calls": false,
  "log_state_changes": false,
  "log_websocket_events": false,
  "show_dev_tools": false
}
```

## Backend Configuration

### Settings

- **`enabled`**: Master switch for all debug features (default: `false`)
- **`log_level`**: Logging level - one of: `trace`, `debug`, `info`, `warn`, `error` (default: `info`)
- **`log_requests`**: Log all HTTP requests (default: `false`)
- **`log_database_queries`**: Log SQL queries and results (default: `false`)
- **`log_websocket_messages`**: Log WebSocket messages (default: `false`)

### Environment Variable Override

You can override any setting using environment variables with the prefix `APP_DEBUG__`:

```bash
# Enable debug mode
export APP_DEBUG__ENABLED=true

# Enable request logging
export APP_DEBUG__LOG_REQUESTS=true

# Change log level
export APP_DEBUG__LOG_LEVEL=debug
```

Add these to your `.env` file:

```bash
APP_DEBUG__ENABLED=true
APP_DEBUG__LOG_REQUESTS=true
APP_DEBUG__LOG_DATABASE_QUERIES=true
APP_DEBUG__LOG_WEBSOCKET_MESSAGES=true
APP_DEBUG__LOG_LEVEL=debug
```

### Usage in Code

The debug configuration is available through the `AppConfig` struct:

```rust
use crate::config::AppConfig;

let config = AppConfig::load()?;

if config.debug.enabled && config.debug.log_requests {
    tracing::debug!("Processing request: {:?}", request);
}
```

## Frontend Configuration

### Settings

- **`enabled`**: Master switch for all debug features (default: `false`)
- **`log_api_calls`**: Log all API calls to the console (default: `false`)
- **`log_state_changes`**: Log state management changes (default: `false`)
- **`log_websocket_events`**: Log WebSocket events (default: `false`)
- **`show_dev_tools`**: Show development tools in the UI (default: `false`)

### Usage in Code

Import and use the debug utilities in your TypeScript/React code:

```typescript
import { debug, shouldLogApiCalls, isDebugEnabled } from '@/config/debug';

// Using debug utilities
debug.api('Fetching data from', endpoint);
debug.state('State updated:', newState);
debug.ws('WebSocket message received:', message);
debug.log('General debug info');

// Conditional logic
if (shouldLogApiCalls()) {
  console.log('API call details:', details);
}

if (isDebugEnabled()) {
  // Show debug UI elements
}
```

### Loading Configuration

The debug configuration is loaded asynchronously. Load it in your app initialization:

```typescript
import { loadDebugConfig } from '@/config/debug';

// In your App.tsx or main entry point
useEffect(() => {
  loadDebugConfig().then((config) => {
    console.log('Debug config loaded:', config);
  });
}, []);
```

## Local Development Overrides

For local development, you can create override files that are ignored by git:

1. **Backend**: Create `debug.config.local.json` (automatically merged with `debug.config.json`)
2. **Frontend**: Create `frontend/public/debug.config.local.json`

These files are listed in `.gitignore` so your local settings won't be committed.

## Production

By default, all debug features are **disabled** (`enabled: false`). This ensures:

- No performance impact in production
- No sensitive information logged
- Clean console output for end users

## Best Practices

1. **Never commit with debug enabled**: Always ensure `enabled: false` before committing
2. **Use specific flags**: Enable only the logging you need instead of enabling everything
3. **Sensitive data**: Avoid logging passwords, tokens, or sensitive user data even in debug mode
4. **Performance**: Debug logging can impact performance; use it judiciously
5. **Local overrides**: Use `.local.json` files for your personal debug preferences

## Examples

### Enable All Debug Logging (Development)

**Backend** (`debug.config.json`):
```json
{
  "debug": {
    "enabled": true,
    "log_level": "debug",
    "log_requests": true,
    "log_database_queries": true,
    "log_websocket_messages": true
  }
}
```

**Frontend** (`frontend/public/debug.config.json`):
```json
{
  "enabled": true,
  "log_api_calls": true,
  "log_state_changes": true,
  "log_websocket_events": true,
  "show_dev_tools": true
}
```

### Debug Only API Calls

**Frontend**:
```json
{
  "enabled": true,
  "log_api_calls": true,
  "log_state_changes": false,
  "log_websocket_events": false,
  "show_dev_tools": false
}
```

### Production (Default)

Both files should have:
```json
{
  "enabled": false,
  ...
}
```
