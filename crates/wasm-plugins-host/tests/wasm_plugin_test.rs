use wasm_plugins_host::{PluginManager, PluginMetadata, SimplePlugin, Plugin, HttpResponse};
use std::sync::Arc;
use std::collections::HashMap;

#[test]
fn test_plugin_manager_creation() {
    let plugin_manager = PluginManager::new();
    assert!(plugin_manager.list_plugins().is_empty());
}

#[test]
fn test_plugin_metadata() {
    let metadata = PluginMetadata {
        name: "test-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "A test plugin".to_string(),
        author: "Test Author".to_string(),
        entry_point: "execute".to_string(),
        permissions: vec!["read".to_string(), "write".to_string()],
        capabilities: vec!["http".to_string(), "database".to_string()],
    };
    
    assert_eq!(metadata.name, "test-plugin");
    assert_eq!(metadata.version, "1.0.0");
    assert_eq!(metadata.description, "A test plugin");
    assert_eq!(metadata.author, "Test Author");
    assert_eq!(metadata.entry_point, "execute");
    assert_eq!(metadata.permissions.len(), 2);
    assert_eq!(metadata.capabilities.len(), 2);
}

#[test]
fn test_simple_plugin() {
    let metadata = PluginMetadata {
        name: "simple-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "A simple plugin".to_string(),
        author: "Test Author".to_string(),
        entry_point: "execute".to_string(),
        permissions: vec![],
        capabilities: vec![],
    };
    
    let mut plugin = SimplePlugin::new(metadata);
    assert!(plugin.init().is_ok());
    
    let result = plugin.execute("test input");
    assert!(result.is_ok());
    assert!(result.unwrap().contains("simple-plugin"));
}

#[test]
fn test_plugin_manager_load_and_execute() {
    let mut plugin_manager = PluginManager::new();
    
    // Create plugin metadata
    let metadata = PluginMetadata {
        name: "test-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "A test plugin".to_string(),
        author: "Test Author".to_string(),
        entry_point: "execute".to_string(),
        permissions: vec![],
        capabilities: vec![],
    };
    
    // Create a simple plugin
    let plugin = SimplePlugin::new(metadata);
    
    // Load the plugin into the manager
    let result = plugin_manager.load_plugin("test".to_string(), Arc::new(plugin));
    assert!(result.is_ok());
    
    // Execute the plugin
    let result = plugin_manager.execute_plugin("test", "Hello, Plugin!");
    assert!(result.is_ok());
    assert!(result.unwrap().contains("test-plugin"));
}

#[test]
fn test_plugin_manager_list_plugins() {
    let plugin_manager = PluginManager::new();
    let plugins = plugin_manager.list_plugins();
    assert_eq!(plugins.len(), 0);
}

#[test]
fn test_plugin_http_handling() {
    let metadata = PluginMetadata {
        name: "http-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "An HTTP handling plugin".to_string(),
        author: "Test Author".to_string(),
        entry_point: "handle_request".to_string(),
        permissions: vec![],
        capabilities: vec!["http".to_string()],
    };
    
    let plugin = SimplePlugin::new(metadata);
    let response = plugin.handle_http_request("GET", "/test", "test body");
    assert!(response.is_ok());
    
    let response = response.unwrap();
    assert_eq!(response.status, 200);
    assert!(response.body.contains("GET"));
    assert!(response.body.contains("/test"));
    assert!(response.body.contains("http-plugin"));
}

#[test]
fn test_plugin_database_access() {
    let metadata = PluginMetadata {
        name: "database-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "A database access plugin".to_string(),
        author: "Test Author".to_string(),
        entry_point: "access_db".to_string(),
        permissions: vec!["database".to_string()],
        capabilities: vec!["database".to_string()],
    };
    
    let plugin = SimplePlugin::new(metadata);
    let result = plugin.access_database("SELECT * FROM users");
    assert!(result.is_ok());
    
    let data = result.unwrap();
    assert!(!data.is_empty());
    assert_eq!(data[0]["query"], "SELECT * FROM users");
    assert_eq!(data[0]["plugin"], "database-plugin");
}

#[test]
fn test_plugin_manager_http_request() {
    let mut plugin_manager = PluginManager::new();
    
    // Create plugin metadata
    let metadata = PluginMetadata {
        name: "manager-test-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "A plugin for manager testing".to_string(),
        author: "Test Author".to_string(),
        entry_point: "execute".to_string(),
        permissions: vec![],
        capabilities: vec!["http".to_string()],
    };
    
    // Create a simple plugin
    let plugin = SimplePlugin::new(metadata);
    
    // Load the plugin into the manager
    let result = plugin_manager.load_plugin("http-test".to_string(), Arc::new(plugin));
    assert!(result.is_ok());
    
    // Handle HTTP request through the manager
    let response = plugin_manager.handle_plugin_http_request("http-test", "POST", "/api/test", "test data");
    assert!(response.is_ok());
    
    let response = response.unwrap();
    assert_eq!(response.status, 200);
    assert!(response.body.contains("manager-test-plugin"));
}

#[test]
fn test_plugin_manager_database_access() {
    let mut plugin_manager = PluginManager::new();
    
    // Create plugin metadata
    let metadata = PluginMetadata {
        name: "db-test-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "A plugin for database testing".to_string(),
        author: "Test Author".to_string(),
        entry_point: "execute".to_string(),
        permissions: vec!["database".to_string()],
        capabilities: vec!["database".to_string()],
    };
    
    // Create a simple plugin
    let plugin = SimplePlugin::new(metadata);
    
    // Load the plugin into the manager
    let result = plugin_manager.load_plugin("db-test".to_string(), Arc::new(plugin));
    assert!(result.is_ok());
    
    // Access database through the manager
    let result = plugin_manager.plugin_database_access("db-test", "SELECT * FROM test_table");
    assert!(result.is_ok());
    
    let data = result.unwrap();
    assert!(!data.is_empty());
    assert_eq!(data[0]["query"], "SELECT * FROM test_table");
    assert_eq!(data[0]["plugin"], "db-test-plugin");
}