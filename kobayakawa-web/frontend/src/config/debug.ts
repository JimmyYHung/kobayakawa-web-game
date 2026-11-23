export interface DebugConfig {
  enabled: boolean;
  log_api_calls: boolean;
  log_state_changes: boolean;
  log_websocket_events: boolean;
  show_dev_tools: boolean;
}

const defaultConfig: DebugConfig = {
  enabled: false,
  log_api_calls: false,
  log_state_changes: false,
  log_websocket_events: false,
  show_dev_tools: false,
};

let debugConfig: DebugConfig = { ...defaultConfig };

export async function loadDebugConfig(): Promise<DebugConfig> {
  try {
    const response = await fetch('/debug.config.json');
    if (response.ok) {
      const config = await response.json();
      debugConfig = { ...defaultConfig, ...config };
      console.log('Debug configuration loaded:', debugConfig);
    } else {
      console.warn('Debug config not found, using defaults');
    }
  } catch (error) {
    console.warn('Failed to load debug config, using defaults:', error);
  }
  return debugConfig;
}

export function getDebugConfig(): DebugConfig {
  return debugConfig;
}

export function isDebugEnabled(): boolean {
  return debugConfig.enabled;
}

export function shouldLogApiCalls(): boolean {
  return debugConfig.enabled && debugConfig.log_api_calls;
}

export function shouldLogStateChanges(): boolean {
  return debugConfig.enabled && debugConfig.log_state_changes;
}

export function shouldLogWebSocketEvents(): boolean {
  return debugConfig.enabled && debugConfig.log_websocket_events;
}

export function shouldShowDevTools(): boolean {
  return debugConfig.enabled && debugConfig.show_dev_tools;
}

// Debug logging utilities
export const debug = {
  api: (...args: any[]) => {
    if (shouldLogApiCalls()) {
      console.log('[API]', ...args);
    }
  },
  state: (...args: any[]) => {
    if (shouldLogStateChanges()) {
      console.log('[STATE]', ...args);
    }
  },
  ws: (...args: any[]) => {
    if (shouldLogWebSocketEvents()) {
      console.log('[WS]', ...args);
    }
  },
  log: (...args: any[]) => {
    if (isDebugEnabled()) {
      console.log('[DEBUG]', ...args);
    }
  },
};
