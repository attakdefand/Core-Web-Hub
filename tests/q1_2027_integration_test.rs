//! Comprehensive integration tests for all Q1 2027 features

use core_feature_flags::{FeatureFlag, FeatureFlagManager};
use core_codegen::{generate_module, FieldDefinition};
use wasm_plugins_host::{PluginManager, PluginMetadata, SimplePlugin};
use std::sync::Arc;

#[test]
fn test_wasm_plugin_system() {
    let mut plugin_manager = PluginManager::new();
    
    let metadata = PluginMetadata {
        name: "integration-test-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "An integration test plugin".to_string(),
        author: "Integration Test".to_string(),
        entry_point: "execute".to_string(),
    };
    
    let plugin = SimplePlugin::new(metadata);
    let result = plugin_manager.load_plugin("test".to_string(), Arc::new(plugin));
    assert!(result.is_ok());
    
    let plugins = plugin_manager.list_plugins();
    assert_eq!(plugins.len(), 1);
    assert_eq!(plugins[0].name, "integration-test-plugin");
}

#[test]
fn test_feature_flag_management() {
    let mut manager = FeatureFlagManager::new();
    
    let flag = FeatureFlag {
        name: "integration-test-flag".to_string(),
        description: "An integration test feature flag".to_string(),
        enabled: false,
        rollout_percentage: 100,
        tags: vec!["integration".to_string()],
    };
    
    manager.add_flag(flag);
    
    assert_eq!(manager.list_flags().len(), 1);
    assert_eq!(manager.is_enabled("integration-test-flag"), false);
    
    manager.enable_flag("integration-test-flag").unwrap();
    assert_eq!(manager.is_enabled("integration-test-flag"), true);
}

#[tokio::test]
async fn test_code_generation_tools() {
    let fields = vec![
        FieldDefinition {
            name: "id".to_string(),
            field_type: "String".to_string(),
            is_optional: false,
        },
        FieldDefinition {
            name: "name".to_string(),
            field_type: "String".to_string(),
            is_optional: false,
        },
    ];
    
    // This test just verifies that the function can be called without error
    // In a real test, we would check that the files were generated correctly
    let result = generate_module("integration_test", "IntegrationTest", fields).await;
    assert!(result.is_ok());
}

#[test]
fn test_feature_interoperability() {
    // Test that all components can work together
    
    // Create a plugin manager
    let mut plugin_manager = PluginManager::new();
    
    // Create a feature flag manager
    let mut flag_manager = FeatureFlagManager::new();
    
    // Add a plugin
    let plugin_metadata = PluginMetadata {
        name: "interop-plugin".to_string(),
        version: "1.0.0".to_string(),
        description: "An interoperability test plugin".to_string(),
        author: "Interop Test".to_string(),
        entry_point: "execute".to_string(),
    };
    
    let plugin = SimplePlugin::new(plugin_metadata);
    plugin_manager.load_plugin("interop".to_string(), Arc::new(plugin)).unwrap();
    
    // Add a feature flag
    let flag = FeatureFlag {
        name: "interop-flag".to_string(),
        description: "An interoperability test feature flag".to_string(),
        enabled: true,
        rollout_percentage: 50,
        tags: vec!["interop".to_string()],
    };
    
    flag_manager.add_flag(flag);
    
    // Verify both systems work
    assert_eq!(plugin_manager.list_plugins().len(), 1);
    assert_eq!(flag_manager.list_flags().len(), 1);
    assert_eq!(flag_manager.is_enabled("interop-flag"), true);
}