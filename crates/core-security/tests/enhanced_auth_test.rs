use core_security::enhanced_auth::{EnhancedAuthService, ApiKeyAuth, MfaProvider, MfaConfig};

#[test]
fn test_enhanced_auth_service_creation() {
    let auth_service = EnhancedAuthService::new("test_secret");
    assert!(true); // If we get here, the service was created successfully
}

#[test]
fn test_api_key_management() {
    let mut auth_service = EnhancedAuthService::new("test_secret");
    
    let api_key = ApiKeyAuth {
        key: "test_key_123".to_string(),
        name: "Test API Key".to_string(),
        permissions: vec!["read".to_string(), "write".to_string()],
    };
    
    auth_service.add_api_key(api_key);
    
    let retrieved_key = auth_service.validate_api_key("test_key_123");
    assert!(retrieved_key.is_some());
    assert_eq!(retrieved_key.unwrap().name, "Test API Key");
    
    let invalid_key = auth_service.validate_api_key("invalid_key");
    assert!(invalid_key.is_none());
}

#[test]
fn test_session_management() {
    let mut auth_service = EnhancedAuthService::new("test_secret");
    
    let session = auth_service.create_session(
        "user123", 
        Some("192.168.1.1".to_string()), 
        Some("Mozilla/5.0".to_string())
    );
    
    assert!(!session.session_id.is_empty());
    assert_eq!(session.user_id, "user123");
    assert_eq!(session.ip_address, Some("192.168.1.1".to_string()));
    assert_eq!(session.user_agent, Some("Mozilla/5.0".to_string()));
    
    let retrieved_session = auth_service.validate_session(&session.session_id);
    assert!(retrieved_session.is_some());
    assert_eq!(retrieved_session.unwrap().user_id, "user123");
    
    let invalidated = auth_service.invalidate_session(&session.session_id);
    assert!(invalidated);
    
    let retrieved_session_after_invalidation = auth_service.validate_session(&session.session_id);
    assert!(retrieved_session_after_invalidation.is_none());
}

#[test]
fn test_mfa_configuration() {
    let mut auth_service = EnhancedAuthService::new("test_secret");
    
    let mfa_config = MfaConfig {
        providers: vec![MfaProvider::Totp, MfaProvider::Sms],
        required: true,
    };
    
    auth_service.set_mfa_config(mfa_config);
    
    assert!(auth_service.is_mfa_required());
}

#[test]
fn test_oauth2_provider_management() {
    let mut auth_service = EnhancedAuthService::new("test_secret");
    
    let oauth2_provider = core_security::enhanced_auth::OAuth2Provider {
        name: "google".to_string(),
        client_id: "test_client_id".to_string(),
        client_secret: "test_client_secret".to_string(),
        redirect_uri: "http://localhost:8080/callback".to_string(),
        scopes: vec!["openid".to_string(), "profile".to_string()],
    };
    
    auth_service.add_oauth2_provider(oauth2_provider);
    
    let retrieved_provider = auth_service.get_oauth2_provider("google");
    assert!(retrieved_provider.is_some());
    assert_eq!(retrieved_provider.unwrap().client_id, "test_client_id");
    
    let invalid_provider = auth_service.get_oauth2_provider("facebook");
    assert!(invalid_provider.is_none());
}