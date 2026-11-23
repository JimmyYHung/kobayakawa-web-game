/// Example demonstrating debug configuration usage
/// 
/// Run with: cargo run --example debug_usage

use kobayakawa_web::config::AppConfig;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration (reads debug.config.json and environment variables)
    let config = AppConfig::load()?;

    println!("=== Debug Configuration Example ===\n");
    
    println!("Debug enabled: {}", config.debug.enabled);
    println!("Log level: {}", config.debug.log_level);
    println!("Log requests: {}", config.debug.log_requests);
    println!("Log database queries: {}", config.debug.log_database_queries);
    println!("Log WebSocket messages: {}", config.debug.log_websocket_messages);
    
    println!("\n=== Usage Examples ===\n");
    
    // Example 1: Conditional logging based on debug settings
    if config.debug.enabled && config.debug.log_requests {
        println!("✓ Request logging is enabled");
        println!("  You would see HTTP request details in logs");
    } else {
        println!("✗ Request logging is disabled");
    }
    
    // Example 2: Log level checking
    if config.debug.enabled {
        match config.debug.log_level.as_str() {
            "trace" | "debug" => {
                println!("✓ Detailed logging enabled (trace/debug level)");
            }
            "info" => {
                println!("✓ Standard logging enabled (info level)");
            }
            "warn" | "error" => {
                println!("⚠ Minimal logging enabled (warn/error level)");
            }
            _ => {
                println!("⚠ Unknown log level: {}", config.debug.log_level);
            }
        }
    }
    
    // Example 3: Database query logging
    if config.debug.enabled && config.debug.log_database_queries {
        println!("✓ Database query logging is enabled");
        println!("  SQL queries and their execution time will be logged");
    }
    
    // Example 4: WebSocket debugging
    if config.debug.enabled && config.debug.log_websocket_messages {
        println!("✓ WebSocket message logging is enabled");
        println!("  All WS messages (send/receive) will be logged");
    }
    
    println!("\n=== Configuration Override ===\n");
    println!("You can override settings with environment variables:");
    println!("  export APP_DEBUG__ENABLED=true");
    println!("  export APP_DEBUG__LOG_REQUESTS=true");
    println!("  export APP_DEBUG__LOG_LEVEL=debug");
    
    println!("\n=== Tips ===\n");
    println!("1. Keep 'enabled: false' in production");
    println!("2. Use specific flags instead of enabling everything");
    println!("3. Create debug.config.local.json for local overrides (git-ignored)");
    println!("4. Check DEBUG_CONFIG.md for full documentation");
    
    Ok(())
}
