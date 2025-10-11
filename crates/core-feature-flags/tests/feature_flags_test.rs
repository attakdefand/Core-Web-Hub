use core_feature_flags::{FeatureFlag, FeatureFlagStore, FeatureFlagManager};
use tempfile::tempdir;

#[test]
fn test_feature_flag_creation() {
    let flag = FeatureFlag {
        name: "test-flag".to_string(),
        description: "A test feature flag".to_string(),
        enabled: true,
        rollout_percentage: 100,
        tags: vec!["test".to_string()],
    };
    
    assert_eq!(flag.name, "test-flag");
    assert_eq!(flag.description, "A test feature flag");
    assert_eq!(flag.enabled, true);
    assert_eq!(flag.rollout_percentage, 100);
    assert_eq!(flag.tags, vec!["test"]);
}

#[test]
fn test_feature_flag_store() {
    let mut store = FeatureFlagStore::new();
    
    let flag = FeatureFlag {
        name: "test-flag".to_string(),
        description: "A test feature flag".to_string(),
        enabled: true,
        rollout_percentage: 100,
        tags: vec!["test".to_string()],
    };
    
    store.add_flag(flag);
    
    assert_eq!(store.list_flags().len(), 1);
    
    let retrieved_flag = store.get_flag("test-flag");
    assert!(retrieved_flag.is_some());
    assert_eq!(retrieved_flag.unwrap().name, "test-flag");
    
    assert_eq!(store.is_enabled("test-flag"), true);
    
    store.disable_flag("test-flag").unwrap();
    assert_eq!(store.is_enabled("test-flag"), false);
    
    store.enable_flag("test-flag").unwrap();
    assert_eq!(store.is_enabled("test-flag"), true);
    
    let removed_flag = store.remove_flag("test-flag");
    assert!(removed_flag.is_some());
    assert_eq!(store.list_flags().len(), 0);
}

#[tokio::test]
async fn test_feature_flag_store_persistence() {
    let mut store = FeatureFlagStore::new();
    
    let flag = FeatureFlag {
        name: "persistent-flag".to_string(),
        description: "A persistent feature flag".to_string(),
        enabled: true,
        rollout_percentage: 50,
        tags: vec!["persistence".to_string()],
    };
    
    store.add_flag(flag);
    
    // Create a temporary directory for testing
    let temp_dir = tempdir().unwrap();
    let file_path = temp_dir.path().join("flags.json");
    let file_path_str = file_path.to_str().unwrap();
    
    // Save the store to a file
    assert!(store.save_to_file(file_path_str).await.is_ok());
    
    // Load the store from the file
    let loaded_store = FeatureFlagStore::load_from_file(file_path_str).await.unwrap();
    
    assert_eq!(loaded_store.list_flags().len(), 1);
    
    let loaded_flag = loaded_store.get_flag("persistent-flag").unwrap();
    assert_eq!(loaded_flag.name, "persistent-flag");
    assert_eq!(loaded_flag.enabled, true);
    assert_eq!(loaded_flag.rollout_percentage, 50);
}

#[test]
fn test_feature_flag_manager() {
    let mut manager = FeatureFlagManager::new();
    
    let flag = FeatureFlag {
        name: "manager-flag".to_string(),
        description: "A flag managed by FeatureFlagManager".to_string(),
        enabled: false,
        rollout_percentage: 75,
        tags: vec!["manager".to_string()],
    };
    
    manager.add_flag(flag);
    
    assert_eq!(manager.list_flags().len(), 1);
    assert_eq!(manager.is_enabled("manager-flag"), false);
    
    manager.enable_flag("manager-flag").unwrap();
    assert_eq!(manager.is_enabled("manager-flag"), true);
    
    manager.disable_flag("manager-flag").unwrap();
    assert_eq!(manager.is_enabled("manager-flag"), false);
    
    let removed_flag = manager.remove_flag("manager-flag");
    assert!(removed_flag.is_some());
    assert_eq!(manager.list_flags().len(), 0);
}