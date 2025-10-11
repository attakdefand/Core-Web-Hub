use wasm_plugins_host::{PluginManager, WasmPlugin, PluginMetadata};
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Create a plugin manager
    let mut plugin_manager = PluginManager::new();
    
    // Create plugin metadata
    let metadata = PluginMetadata {
        name: "example-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "An example WASM plugin".to_string(),
        author: "Core Web Team".to_string(),
        entry_point: "execute".to_string(),
    };
    
    // For demonstration purposes, we'll create a mock plugin
    // In a real implementation, we would load a compiled WASM file
    let mock_wasm_bytes = include_bytes!("../crates/wasm-plugins-host/src/lib.rs");
    
    // Create and load the plugin
    let mut plugin = WasmPlugin::new(mock_wasm_bytes, metadata)?;
    plugin.init()?;
    
    // Load the plugin into the manager
    plugin_manager.load_plugin("example".to_string(), Arc::new(plugin))?;
    
    // Execute the plugin
    let result = plugin_manager.execute_plugin("example", "Hello, WASM!")?;
    println!("Plugin execution result: {}", result);
    
    Ok(())
}