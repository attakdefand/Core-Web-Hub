//! Integration tests for the core-tenancy crate

use core_tenancy::{
    TenantId, Tenant, TenantStatus, TenantConfig, TenantManager,
    TenantContext, TenantDatabaseConnection, TenantCache
};

#[test]
fn test_tenant_lifecycle() {
    let mut manager = TenantManager::new();
    
    // Create tenant
    let config = TenantConfig {
        max_users: Some(100),
        storage_quota_bytes: Some(1024 * 1024 * 1024), // 1GB
        custom_domain: Some("test.example.com".to_string()),
        feature_flags: std::collections::HashMap::new(),
        custom_config: std::collections::HashMap::new(),
    };
    
    let tenant_id = manager.create_tenant(
        "Acme Corporation".to_string(),
        "acme".to_string(),
        config
    ).expect("Failed to create tenant");
    
    // Verify tenant was created
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant");
    
    assert_eq!(tenant.name, "Acme Corporation");
    assert_eq!(tenant.slug, "acme");
    assert_eq!(tenant.status, TenantStatus::Active);
    assert_eq!(tenant.config.max_users, Some(100));
    assert_eq!(tenant.config.storage_quota_bytes, Some(1024 * 1024 * 1024));
    assert_eq!(tenant.config.custom_domain, Some("test.example.com".to_string()));
    
    // Test tenant lookup by slug
    let tenant_by_slug = manager.get_tenant_by_slug("acme")
        .expect("Failed to get tenant by slug");
    
    assert_eq!(tenant_by_slug.id, tenant_id);
    
    // Suspend tenant
    manager.suspend_tenant(&tenant_id)
        .expect("Failed to suspend tenant");
    
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant after suspension");
    
    assert_eq!(tenant.status, TenantStatus::Suspended);
    
    // Activate tenant
    manager.activate_tenant(&tenant_id)
        .expect("Failed to activate tenant");
    
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant after activation");
    
    assert_eq!(tenant.status, TenantStatus::Active);
}

#[test]
fn test_tenant_feature_flags() {
    let mut manager = TenantManager::new();
    
    // Create tenant with feature flags
    let mut feature_flags = std::collections::HashMap::new();
    feature_flags.insert("premium_support".to_string(), true);
    feature_flags.insert("advanced_analytics".to_string(), false);
    feature_flags.insert("beta_features".to_string(), true);
    
    let config = TenantConfig {
        feature_flags,
        ..Default::default()
    };
    
    let tenant_id = manager.create_tenant(
        "Feature Test Tenant".to_string(),
        "features".to_string(),
        config
    ).expect("Failed to create tenant");
    
    // Test feature flag checks
    assert!(manager.is_feature_enabled(&tenant_id, "premium_support"));
    assert!(!manager.is_feature_enabled(&tenant_id, "advanced_analytics"));
    assert!(manager.is_feature_enabled(&tenant_id, "beta_features"));
    assert!(!manager.is_feature_enabled(&tenant_id, "nonexistent_feature"));
}

#[test]
fn test_multiple_tenants() {
    let mut manager = TenantManager::new();
    
    // Create multiple tenants
    let tenant1_id = manager.create_tenant(
        "First Tenant".to_string(),
        "first".to_string(),
        TenantConfig::default()
    ).expect("Failed to create first tenant");
    
    let tenant2_id = manager.create_tenant(
        "Second Tenant".to_string(),
        "second".to_string(),
        TenantConfig::default()
    ).expect("Failed to create second tenant");
    
    // Verify both tenants exist
    assert!(manager.get_tenant(&tenant1_id).is_some());
    assert!(manager.get_tenant(&tenant2_id).is_some());
    
    // Verify lookup by slug works for both
    assert!(manager.get_tenant_by_slug("first").is_some());
    assert!(manager.get_tenant_by_slug("second").is_some());
    
    // List all tenants
    let tenants = manager.list_tenants();
    assert_eq!(tenants.len(), 2);
    
    // Suspend one tenant
    manager.suspend_tenant(&tenant1_id)
        .expect("Failed to suspend first tenant");
    
    // Verify suspension
    let tenant1 = manager.get_tenant(&tenant1_id)
        .expect("Failed to get first tenant");
    assert_eq!(tenant1.status, TenantStatus::Suspended);
    
    // Second tenant should still be active
    let tenant2 = manager.get_tenant(&tenant2_id)
        .expect("Failed to get second tenant");
    assert_eq!(tenant2.status, TenantStatus::Active);
}

#[test]
fn test_tenant_context_operations() {
    let tenant = Tenant {
        id: TenantId::new("test-tenant".to_string()),
        name: "Test Tenant".to_string(),
        slug: "test".to_string(),
        status: TenantStatus::Active,
        config: TenantConfig::default(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };
    
    let mut context = TenantContext::new(tenant);
    
    // Test basic context operations
    assert_eq!(context.tenant_id().0, "test-tenant");
    assert_eq!(context.tenant_slug(), "test");
    
    // Test request data
    context.set_request_data(
        "session_id".to_string(),
        serde_json::json!("session_123")
    );
    
    context.set_request_data(
        "user_role".to_string(),
        serde_json::json!("admin")
    );
    
    let session_id = context.get_request_data("session_id");
    assert!(session_id.is_some());
    assert_eq!(session_id.unwrap(), "session_123");
    
    let user_role = context.get_request_data("user_role");
    assert!(user_role.is_some());
    assert_eq!(user_role.unwrap(), "admin");
}

#[test]
fn test_tenant_database_connection() {
    let tenant = Tenant {
        id: TenantId::new("db-test-tenant".to_string()),
        name: "Database Test Tenant".to_string(),
        slug: "db-test".to_string(),
        status: TenantStatus::Active,
        config: TenantConfig::default(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };
    
    let context = TenantContext::new(tenant);
    let db_conn = TenantDatabaseConnection::new(
        "postgresql://localhost/myapp".to_string(),
        context
    );
    
    // Test connection string generation
    let conn_string = db_conn.connection_string();
    assert!(conn_string.starts_with("postgresql://localhost/myapp?schema="));
    assert!(conn_string.contains("db-test"));
}

#[test]
fn test_tenant_cache() {
    let tenant = Tenant {
        id: TenantId::new("cache-test-tenant".to_string()),
        name: "Cache Test Tenant".to_string(),
        slug: "cache-test".to_string(),
        status: TenantStatus::Active,
        config: TenantConfig::default(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };
    
    let context = TenantContext::new(tenant);
    let cache = TenantCache::new("myapp".to_string(), context);
    
    // Test key generation
    let key = cache.tenant_key("user_session_123");
    assert_eq!(key, "myapp:cache-test:user_session_123");
}

#[test]
fn test_tenant_config_custom_values() {
    let mut manager = TenantManager::new();
    
    // Create tenant with custom configuration
    let mut custom_config = std::collections::HashMap::new();
    custom_config.insert("theme".to_string(), serde_json::json!("dark"));
    custom_config.insert("language".to_string(), serde_json::json!("en-US"));
    custom_config.insert("timezone".to_string(), serde_json::json!("UTC"));
    
    let config = TenantConfig {
        custom_config,
        ..Default::default()
    };
    
    let tenant_id = manager.create_tenant(
        "Config Test Tenant".to_string(),
        "config-test".to_string(),
        config
    ).expect("Failed to create tenant");
    
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant");
    
    assert_eq!(tenant.config.custom_config.len(), 3);
    assert_eq!(tenant.config.custom_config.get("theme").unwrap(), "dark");
    assert_eq!(tenant.config.custom_config.get("language").unwrap(), "en-US");
    assert_eq!(tenant.config.custom_config.get("timezone").unwrap(), "UTC");
}

#[test]
fn test_tenant_manager_error_handling() {
    let mut manager = TenantManager::new();
    
    // Try to get non-existent tenant
    let fake_id = TenantId::new("nonexistent".to_string());
    assert!(manager.get_tenant(&fake_id).is_none());
    
    // Try to update non-existent tenant
    let result = manager.update_tenant_config(&fake_id, TenantConfig::default());
    assert!(result.is_err());
    
    // Try to suspend non-existent tenant
    let result = manager.suspend_tenant(&fake_id);
    assert!(result.is_err());
    
    // Try to activate non-existent tenant
    let result = manager.activate_tenant(&fake_id);
    assert!(result.is_err());
}