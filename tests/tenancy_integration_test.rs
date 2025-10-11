//! Project-level integration tests for multi-tenancy capabilities

use core_tenancy::{
    TenantId, Tenant, TenantStatus, TenantConfig, TenantManager,
    TenantContext, TenantDatabaseConnection
};

#[test]
fn test_multi_tenancy_with_data_isolation() {
    // Test that tenants are properly isolated from each other
    
    let mut manager = TenantManager::new();
    
    // Create two tenants
    let tenant1_id = manager.create_tenant(
        "Tenant One".to_string(),
        "tenant1".to_string(),
        TenantConfig::default()
    ).expect("Failed to create tenant 1");
    
    let tenant2_id = manager.create_tenant(
        "Tenant Two".to_string(),
        "tenant2".to_string(),
        TenantConfig::default()
    ).expect("Failed to create tenant 2");
    
    // Get tenant objects
    let tenant1 = manager.get_tenant(&tenant1_id)
        .expect("Failed to get tenant 1")
        .clone();
        
    let tenant2 = manager.get_tenant(&tenant2_id)
        .expect("Failed to get tenant 2")
        .clone();
    
    // Create tenant contexts
    let context1 = TenantContext::new(tenant1);
    let context2 = TenantContext::new(tenant2);
    
    // Create tenant-specific database connections
    let db_conn1 = TenantDatabaseConnection::new(
        "postgresql://localhost/myapp".to_string(),
        context1
    );
    
    let db_conn2 = TenantDatabaseConnection::new(
        "postgresql://localhost/myapp".to_string(),
        context2
    );
    
    // Verify that database connections are tenant-specific
    let conn_string1 = db_conn1.connection_string();
    let conn_string2 = db_conn2.connection_string();
    
    assert!(conn_string1.contains("tenant1"));
    assert!(conn_string2.contains("tenant2"));
    assert_ne!(conn_string1, conn_string2);
}

#[test]
fn test_tenant_aware_resource_management() {
    // Test that resources are properly managed per tenant
    
    let mut manager = TenantManager::new();
    
    // Create tenant with resource limits
    let mut config = TenantConfig::default();
    config.max_users = Some(50);
    config.storage_quota_bytes = Some(100 * 1024 * 1024); // 100MB
    
    let tenant_id = manager.create_tenant(
        "Resource Limited Tenant".to_string(),
        "limited".to_string(),
        config
    ).expect("Failed to create tenant");
    
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant");
    
    // Verify resource limits are set
    assert_eq!(tenant.config.max_users, Some(50));
    assert_eq!(tenant.config.storage_quota_bytes, Some(100 * 1024 * 1024));
    
    // In a real implementation, we would test resource usage tracking
    // For now, we'll just verify the configuration is stored correctly
}

#[test]
fn test_tenant_feature_isolation() {
    // Test that features are properly isolated per tenant
    
    let mut manager = TenantManager::new();
    
    // Create tenants with different feature sets
    let mut config1 = TenantConfig::default();
    config1.feature_flags.insert("premium_support".to_string(), true);
    config1.feature_flags.insert("advanced_analytics".to_string(), false);
    
    let tenant1_id = manager.create_tenant(
        "Premium Tenant".to_string(),
        "premium".to_string(),
        config1
    ).expect("Failed to create premium tenant");
    
    let mut config2 = TenantConfig::default();
    config2.feature_flags.insert("premium_support".to_string(), false);
    config2.feature_flags.insert("advanced_analytics".to_string(), true);
    
    let tenant2_id = manager.create_tenant(
        "Basic Tenant".to_string(),
        "basic".to_string(),
        config2
    ).expect("Failed to create basic tenant");
    
    // Verify feature isolation
    assert!(manager.is_feature_enabled(&tenant1_id, "premium_support"));
    assert!(!manager.is_feature_enabled(&tenant1_id, "advanced_analytics"));
    
    assert!(!manager.is_feature_enabled(&tenant2_id, "premium_support"));
    assert!(manager.is_feature_enabled(&tenant2_id, "advanced_analytics"));
}

#[test]
fn test_tenant_lifecycle_management() {
    // Test complete tenant lifecycle management
    
    let mut manager = TenantManager::new();
    
    // Create tenant
    let tenant_id = manager.create_tenant(
        "Lifecycle Test Tenant".to_string(),
        "lifecycle".to_string(),
        TenantConfig::default()
    ).expect("Failed to create tenant");
    
    // Verify initial state
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant");
    assert_eq!(tenant.status, TenantStatus::Active);
    assert_eq!(tenant.name, "Lifecycle Test Tenant");
    
    // Suspend tenant
    manager.suspend_tenant(&tenant_id)
        .expect("Failed to suspend tenant");
    
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant after suspension");
    assert_eq!(tenant.status, TenantStatus::Suspended);
    
    // Reactivate tenant
    manager.activate_tenant(&tenant_id)
        .expect("Failed to activate tenant");
    
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant after reactivation");
    assert_eq!(tenant.status, TenantStatus::Active);
    
    // List all tenants and verify our tenant is included
    let tenants = manager.list_tenants();
    assert!(tenants.iter().any(|t| t.id == tenant_id));
}

#[test]
fn test_tenant_custom_configuration() {
    // Test tenant-specific custom configuration
    
    let mut manager = TenantManager::new();
    
    // Create tenant with custom configuration
    let mut custom_config = std::collections::HashMap::new();
    custom_config.insert("brand_color".to_string(), serde_json::json!("#ff0000"));
    custom_config.insert("logo_url".to_string(), serde_json::json!("https://example.com/logo.png"));
    custom_config.insert("support_email".to_string(), serde_json::json!("support@tenant.com"));
    
    let config = TenantConfig {
        custom_config,
        ..Default::default()
    };
    
    let tenant_id = manager.create_tenant(
        "Custom Config Tenant".to_string(),
        "custom".to_string(),
        config
    ).expect("Failed to create tenant");
    
    let tenant = manager.get_tenant(&tenant_id)
        .expect("Failed to get tenant");
    
    // Verify custom configuration
    assert_eq!(tenant.config.custom_config.len(), 3);
    
    let brand_color = tenant.config.custom_config.get("brand_color").unwrap();
    assert_eq!(brand_color, "#ff0000");
    
    let logo_url = tenant.config.custom_config.get("logo_url").unwrap();
    assert_eq!(logo_url, "https://example.com/logo.png");
    
    let support_email = tenant.config.custom_config.get("support_email").unwrap();
    assert_eq!(support_email, "support@tenant.com");
}

#[test]
fn test_multi_tenant_data_access_patterns() {
    // Test data access patterns in a multi-tenant environment
    
    let mut manager = TenantManager::new();
    
    // Create multiple tenants
    let tenants: Vec<TenantId> = (1..=5)
        .map(|i| {
            let tenant_id = manager.create_tenant(
                format!("Tenant {}", i),
                format!("tenant{}", i),
                TenantConfig::default()
            ).expect(&format!("Failed to create tenant {}", i));
            
            tenant_id
        })
        .collect();
    
    // Verify all tenants were created
    assert_eq!(tenants.len(), 5);
    assert_eq!(manager.list_tenants().len(), 5);
    
    // Test bulk operations
    for tenant_id in &tenants {
        let tenant = manager.get_tenant(tenant_id)
            .expect("Failed to get tenant");
        assert_eq!(tenant.status, TenantStatus::Active);
    }
    
    // Suspend half of the tenants
    for tenant_id in &tenants[0..2] {
        manager.suspend_tenant(tenant_id)
            .expect("Failed to suspend tenant");
    }
    
    // Verify suspension status
    for (i, tenant_id) in tenants.iter().enumerate() {
        let tenant = manager.get_tenant(tenant_id)
            .expect("Failed to get tenant");
        
        if i < 2 {
            assert_eq!(tenant.status, TenantStatus::Suspended);
        } else {
            assert_eq!(tenant.status, TenantStatus::Active);
        }
    }
}

#[test]
fn test_tenant_context_with_request_data() {
    // Test tenant context with request-specific data
    
    let tenant = Tenant {
        id: TenantId::new("context-test".to_string()),
        name: "Context Test Tenant".to_string(),
        slug: "context".to_string(),
        status: TenantStatus::Active,
        config: TenantConfig::default(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };
    
    let mut context = TenantContext::new(tenant);
    
    // Add request-specific data
    context.set_request_data(
        "request_id".to_string(),
        serde_json::json!("req_12345")
    );
    
    context.set_request_data(
        "user_id".to_string(),
        serde_json::json!("user_67890")
    );
    
    context.set_request_data(
        "session_data".to_string(),
        serde_json::json!({
            "ip": "192.168.1.100",
            "user_agent": "Mozilla/5.0...",
            "timestamp": "2023-01-01T12:00:00Z"
        })
    );
    
    // Verify request data
    let request_id = context.get_request_data("request_id");
    assert!(request_id.is_some());
    assert_eq!(request_id.unwrap(), "req_12345");
    
    let user_id = context.get_request_data("user_id");
    assert!(user_id.is_some());
    assert_eq!(user_id.unwrap(), "user_67890");
    
    let session_data = context.get_request_data("session_data");
    assert!(session_data.is_some());
    assert!(session_data.unwrap().get("ip").is_some());
}