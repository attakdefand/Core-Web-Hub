//! Integration tests for enhanced WASM plugin capabilities

use wasm_plugins_host::{PluginManager, PluginMetadata, SimplePlugin, Plugin};
use std::sync::Arc;

#[test]
fn test_enhanced_wasm_plugin_capabilities() {
    let mut plugin_manager = PluginManager::new();
    
    // Create plugin with enhanced metadata
    let metadata = PluginMetadata {
        name: "enhanced-plugin".to_string(),
        version: "2.0.0".to_string(),
        description: "An enhanced plugin with advanced capabilities".to_string(),
        author: "Enhanced Author".to_string(),
        entry_point: "main".to_string(),
        permissions: vec!["http".to_string(), "database".to_string(), "filesystem".to_string()],
        capabilities: vec!["http_handling".to_string(), "data_access".to_string(), "custom_logic".to_string()],
    };
    
    // Create a simple plugin
    let plugin = SimplePlugin::new(metadata);
    
    // Load the plugin into the manager
    let result = plugin_manager.load_plugin("enhanced".to_string(), Arc::new(plugin));
    assert!(result.is_ok());
    
    // Verify plugin is loaded
    let plugins = plugin_manager.list_plugins();
    assert_eq!(plugins.len(), 1);
    assert_eq!(plugins[0].name, "enhanced-plugin");
    assert_eq!(plugins[0].version, "2.0.0");
    assert_eq!(plugins[0].permissions.len(), 3);
    assert_eq!(plugins[0].capabilities.len(), 3);
    
    // Execute the plugin
    let result = plugin_manager.execute_plugin("enhanced", "Enhanced test input");
    assert!(result.is_ok());
    assert!(result.unwrap().contains("enhanced-plugin"));
}

#[test]
fn test_wasm_plugin_http_capabilities() {
    let mut plugin_manager = PluginManager::new();
    
    // Create plugin with HTTP capabilities
    let metadata = PluginMetadata {
        name: "http-capable-plugin".to_string(),
        version: "1.5.0".to_string(),
        description: "A plugin with HTTP handling capabilities".to_string(),
        author: "HTTP Author".to_string(),
        entry_point: "handle_request".to_string(),
        permissions: vec!["http".to_string()],
        capabilities: vec!["http_handling".to_string()],
    };
    
    // Create a simple plugin
    let plugin = SimplePlugin::new(metadata);
    
    // Load the plugin into the manager
    let result = plugin_manager.load_plugin("http-capable".to_string(), Arc::new(plugin));
    assert!(result.is_ok());
    
    // Handle HTTP request through the plugin
    let response = plugin_manager.handle_plugin_http_request(
        "http-capable", 
        "GET", 
        "/api/enhanced", 
        "Enhanced request body"
    );
    
    assert!(response.is_ok());
    let response = response.unwrap();
    assert_eq!(response.status, 200);
    assert!(response.body.contains("http-capable-plugin"));
    assert!(response.body.contains("GET"));
    assert!(response.body.contains("/api/enhanced"));
}

#[test]
fn test_wasm_plugin_database_capabilities() {
    let mut plugin_manager = PluginManager::new();
    
    // Create plugin with database capabilities
    let metadata = PluginMetadata {
        name: "database-capable-plugin".to_string(),
        version: "1.2.0".to_string(),
        description: "A plugin with database access capabilities".to_string(),
        author: "Database Author".to_string(),
        entry_point: "query_database".to_string(),
        permissions: vec!["database".to_string()],
        capabilities: vec!["data_access".to_string()],
    };
    
    // Create a simple plugin
    let plugin = SimplePlugin::new(metadata);
    
    // Load the plugin into the manager
    let result = plugin_manager.load_plugin("database-capable".to_string(), Arc::new(plugin));
    assert!(result.is_ok());
    
    // Access database through the plugin
    let result = plugin_manager.plugin_database_access(
        "database-capable", 
        "SELECT id, name FROM enhanced_plugins WHERE version > '1.0'"
    );
    
    assert!(result.is_ok());
    let data = result.unwrap();
    assert!(!data.is_empty());
    assert_eq!(data[0]["query"], "SELECT id, name FROM enhanced_plugins WHERE version > '1.0'");
    assert_eq!(data[0]["plugin"], "database-capable-plugin");
}

#[test]
fn test_multiple_enhanced_plugins() {
    let mut plugin_manager = PluginManager::new();
    
    // Create multiple plugins with different capabilities
    let http_metadata = PluginMetadata {
        name: "multi-http-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "HTTP capable plugin".to_string(),
        author: "Multi Author".to_string(),
        entry_point: "handle_http".to_string(),
        permissions: vec!["http".to_string()],
        capabilities: vec!["http_handling".to_string()],
    };
    
    let db_metadata = PluginMetadata {
        name: "multi-db-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "Database capable plugin".to_string(),
        author: "Multi Author".to_string(),
        entry_point: "access_db".to_string(),
        permissions: vec!["database".to_string()],
        capabilities: vec!["data_access".to_string()],
    };
    
    // Create and load HTTP plugin
    let http_plugin = SimplePlugin::new(http_metadata);
    let result = plugin_manager.load_plugin("multi-http".to_string(), Arc::new(http_plugin));
    assert!(result.is_ok());
    
    // Create and load database plugin
    let db_plugin = SimplePlugin::new(db_metadata);
    let result = plugin_manager.load_plugin("multi-db".to_string(), Arc::new(db_plugin));
    assert!(result.is_ok());
    
    // Verify both plugins are loaded
    let plugins = plugin_manager.list_plugins();
    assert_eq!(plugins.len(), 2);
    
    // Test HTTP plugin
    let http_response = plugin_manager.handle_plugin_http_request(
        "multi-http", 
        "POST", 
        "/multi/test", 
        "Multi test body"
    );
    assert!(http_response.is_ok());
    assert!(http_response.unwrap().body.contains("multi-http-plugin"));
    
    // Test database plugin
    let db_result = plugin_manager.plugin_database_access(
        "multi-db", 
        "SELECT * FROM multi_test"
    );
    assert!(db_result.is_ok());
    assert_eq!(db_result.unwrap()[0]["plugin"], "multi-db-plugin");
}