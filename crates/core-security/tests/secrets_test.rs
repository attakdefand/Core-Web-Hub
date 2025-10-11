use core_security::secrets::{SecretManager, SecretBackend, SecretUtils, SecretAuditLogger};
use std::fs::File;
use std::io::Write;
use tempfile::tempdir;

#[test]
fn test_secret_manager_creation() {
    let secret_manager = SecretManager::new(SecretBackend::Environment);
    assert!(true); // If we get here, the manager was created successfully
}

#[test]
fn test_secret_storage_and_retrieval() {
    let mut secret_manager = SecretManager::new(SecretBackend::Environment);
    
    // Set some secrets
    secret_manager.set_secret("database_url", "postgresql://user:pass@localhost/db");
    secret_manager.set_secret("jwt_secret", "super_secret_key");
    
    // Retrieve secrets
    let db_url = secret_manager.get_secret("database_url");
    assert!(db_url.is_some());
    assert_eq!(db_url.unwrap(), "postgresql://user:pass@localhost/db");
    
    let jwt_secret = secret_manager.get_secret("jwt_secret");
    assert!(jwt_secret.is_some());
    assert_eq!(jwt_secret.unwrap(), "super_secret_key");
    
    // Try to retrieve a non-existent secret
    let non_existent = secret_manager.get_secret("non_existent");
    assert!(non_existent.is_none());
}

#[test]
fn test_secret_deletion() {
    let mut secret_manager = SecretManager::new(SecretBackend::Environment);
    
    // Set a secret
    secret_manager.set_secret("test_key", "test_value");
    
    // Verify it exists
    assert!(secret_manager.get_secret("test_key").is_some());
    
    // Delete the secret
    let deleted = secret_manager.delete_secret("test_key");
    assert!(deleted);
    
    // Verify it's gone
    assert!(secret_manager.get_secret("test_key").is_none());
    
    // Try to delete a non-existent secret
    let deleted_non_existent = secret_manager.delete_secret("non_existent");
    assert!(!deleted_non_existent);
}

#[test]
fn test_secret_listing() {
    let mut secret_manager = SecretManager::new(SecretBackend::Environment);
    
    // Set some secrets
    secret_manager.set_secret("key1", "value1");
    secret_manager.set_secret("key2", "value2");
    secret_manager.set_secret("key3", "value3");
    
    // List secret keys
    let keys = secret_manager.list_secret_keys();
    assert_eq!(keys.len(), 3);
    assert!(keys.contains(&&"key1".to_string()));
    assert!(keys.contains(&&"key2".to_string()));
    assert!(keys.contains(&&"key3".to_string()));
}

#[test]
fn test_secret_utils() {
    // Test data masking
    let sensitive_data = r#"{"password":"secret123","api_key":"key123","normal_field":"value"}"#;
    let masked_data = SecretUtils::mask_sensitive_data(sensitive_data, &["password", "api_key"]);
    assert!(masked_data.contains("[MASKED]"));
    assert!(!masked_data.contains("secret123"));
    assert!(!masked_data.contains("key123"));
    
    // Test secure string generation
    let secure_string = SecretUtils::generate_secure_string(32);
    assert_eq!(secure_string.len(), 32);
    
    // Test secret strength validation
    assert!(SecretUtils::validate_secret_strength("StrongPass123!"));
    assert!(!SecretUtils::validate_secret_strength("weak"));
    assert!(!SecretUtils::validate_secret_strength("weakpass"));
    assert!(!SecretUtils::validate_secret_strength("WeakPass"));
}

#[test]
fn test_secret_audit_logger() {
    let mut audit_logger = SecretAuditLogger::new();
    
    // Log some access events
    audit_logger.log_access("user123", "get", "database_url", Some("192.168.1.1".to_string()));
    audit_logger.log_access("user123", "set", "api_key", Some("192.168.1.1".to_string()));
    audit_logger.log_access("user456", "delete", "old_secret", None);
    
    // Check audit trail
    let audit_trail = audit_logger.get_audit_trail();
    assert_eq!(audit_trail.len(), 3);
    
    assert_eq!(audit_trail[0].user_id, "user123");
    assert_eq!(audit_trail[0].action, "get");
    assert_eq!(audit_trail[0].secret_key, "database_url");
    assert_eq!(audit_trail[0].ip_address, Some("192.168.1.1".to_string()));
    
    assert_eq!(audit_trail[1].user_id, "user123");
    assert_eq!(audit_trail[1].action, "set");
    assert_eq!(audit_trail[1].secret_key, "api_key");
    assert_eq!(audit_trail[1].ip_address, Some("192.168.1.1".to_string()));
    
    assert_eq!(audit_trail[2].user_id, "user456");
    assert_eq!(audit_trail[2].action, "delete");
    assert_eq!(audit_trail[2].secret_key, "old_secret");
    assert_eq!(audit_trail[2].ip_address, None);
}

#[test]
fn test_file_based_secret_loading() {
    // Create a temporary directory and file
    let temp_dir = tempdir().unwrap();
    let file_path = temp_dir.path().join("secrets.json");
    
    // Create test secrets file
    let secrets_content = r#"{"database_url":"postgresql://user:pass@localhost/db","jwt_secret":"super_secret_key"}"#;
    let mut file = File::create(&file_path).unwrap();
    file.write_all(secrets_content.as_bytes()).unwrap();
    
    // Test loading secrets from file
    let mut secret_manager = SecretManager::new(SecretBackend::File);
    let result = secret_manager.load_secrets_from_file(file_path.to_str().unwrap());
    assert!(result.is_ok());
    
    // Verify secrets were loaded
    let db_url = secret_manager.get_secret("database_url");
    assert!(db_url.is_some());
    assert_eq!(db_url.unwrap(), "postgresql://user:pass@localhost/db");
}