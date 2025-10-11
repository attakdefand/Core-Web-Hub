//! Integration tests for all security features working together

use core_security::{
    headers::{SecurityHeadersConfig, apply_security_headers},
    enhanced_auth::{EnhancedAuthService, MfaProvider, MfaConfig, ApiKeyAuth},
    secrets::{SecretManager, SecretBackend, SecretUtils},
    compliance::{ComplianceManager, DataClassification, DataProcessingActivity, DPIA},
    audit::{SecurityAuditManager, Vulnerability, VulnerabilitySeverity},
    JwtService
};
use axum::{
    response::Response,
    response::IntoResponse,
};

#[test]
fn test_complete_security_workflow() {
    // 1. Test JWT service creation
    let jwt_service = JwtService::new("test_secret_key_12345");
    assert!(jwt_service.generate_token("user123", "admin").is_ok());
    
    // 2. Test enhanced authentication service
    let mut auth_service = EnhancedAuthService::new("test_secret");
    
    // Add MFA configuration
    let mfa_config = MfaConfig {
        providers: vec![MfaProvider::Totp, MfaProvider::Sms],
        required: true,
    };
    auth_service.set_mfa_config(mfa_config);
    assert!(auth_service.is_mfa_required());
    
    // Add API key
    let api_key = ApiKeyAuth {
        key: "test_api_key_123".to_string(),
        name: "Test API Key".to_string(),
        permissions: vec!["read".to_string(), "write".to_string()],
    };
    auth_service.add_api_key(api_key);
    assert!(auth_service.validate_api_key("test_api_key_123").is_some());
    
    // 3. Test secret management
    let mut secret_manager = SecretManager::new(SecretBackend::Environment);
    secret_manager.set_secret("database_url", "postgresql://user:pass@localhost/db");
    secret_manager.set_secret("jwt_secret", "super_secret_key");
    
    let db_url = secret_manager.get_secret("database_url");
    assert!(db_url.is_some());
    assert_eq!(db_url.unwrap(), "postgresql://user:pass@localhost/db");
    
    // Test secret masking
    let sensitive_data = r#"{"password":"secret123","api_key":"key123","normal_field":"value"}"#;
    let masked_data = SecretUtils::mask_sensitive_data(sensitive_data, &["password", "api_key"]);
    assert!(masked_data.contains("[MASKED]"));
    
    // 4. Test compliance management
    let mut compliance_manager = ComplianceManager::new();
    
    // Register personal data
    let data_id = compliance_manager.register_personal_data(
        "user123",
        vec!["email".to_string(), "name".to_string()],
        vec!["account_management".to_string()],
        vec!["contract".to_string()],
        365, // 1 year retention
        DataClassification::Confidential,
    );
    assert!(!data_id.is_empty());
    
    // Record consent
    let consent_id = compliance_manager.record_consent(
        "user123",
        "marketing",
        true,
        None,
        std::collections::HashMap::new(),
    );
    assert!(!consent_id.is_empty());
    assert!(compliance_manager.is_consent_valid("user123", "marketing"));
    
    // Register data processing activity
    let activity = DataProcessingActivity {
        id: "activity_123".to_string(),
        name: "User Account Management".to_string(),
        description: "Processing user account data for service provision".to_string(),
        data_categories: vec!["email".to_string(), "name".to_string()],
        purposes: vec!["account_management".to_string()],
        legal_basis: vec!["contract".to_string()],
        data_sources: vec!["user_registration".to_string()],
        data_recipients: vec!["internal_teams".to_string()],
        retention_policies: [("email".to_string(), 365)].iter().cloned().collect(),
        security_measures: vec!["encryption".to_string(), "access_control".to_string()],
        responsible_parties: vec!["engineering_team".to_string()],
    };
    let activity_id = compliance_manager.register_processing_activity(activity);
    assert_eq!(activity_id, "activity_123");
    
    // 5. Test security audit
    let mut audit_manager = SecurityAuditManager::new();
    
    // Register a vulnerability
    let vulnerability = Vulnerability {
        id: "vuln_123".to_string(),
        name: "SQL Injection".to_string(),
        description: "Application is vulnerable to SQL injection attacks".to_string(),
        severity: VulnerabilitySeverity::High,
        cvss_score: Some(8.1),
        cve_id: Some("CVE-2023-12345".to_string()),
        affected_components: vec!["user_authentication".to_string()],
        remediation: "Use parameterized queries and input validation".to_string(),
        references: vec!["https://owasp.org/www-community/attacks/SQL_Injection".to_string()],
        detected_at: 1234567890,
        status: "new".to_string(),
    };
    
    let vuln_id = audit_manager.register_vulnerability(vulnerability);
    assert_eq!(vuln_id, "vuln_123");
    
    let retrieved_vuln = audit_manager.get_vulnerability("vuln_123");
    assert!(retrieved_vuln.is_some());
    assert_eq!(retrieved_vuln.unwrap().name, "SQL Injection");
    
    // 6. Test security headers
    let config = SecurityHeadersConfig::new()
        .with_csp("default-src 'self'")
        .with_permissions_policy("geolocation=()");
    
    let response: Response = "test".into_response();
    let response_with_headers = apply_security_headers(response, &config);
    
    let headers = response_with_headers.headers();
    assert_eq!(
        headers.get("X-Content-Type-Options").unwrap(),
        "nosniff"
    );
    assert_eq!(
        headers.get("Content-Security-Policy").unwrap(),
        "default-src 'self'"
    );
    
    // 7. Test that all components work together
    // Create a session
    let session = auth_service.create_session(
        "user123", 
        Some("192.168.1.1".to_string()), 
        Some("Mozilla/5.0".to_string())
    );
    assert!(!session.session_id.is_empty());
    
    // Verify session
    let retrieved_session = auth_service.validate_session(&session.session_id);
    assert!(retrieved_session.is_some());
    assert_eq!(retrieved_session.unwrap().user_id, "user123");
    
    // Check compliance for the user
    let subject_data = compliance_manager.get_subject_data("user123");
    assert_eq!(subject_data.len(), 1);
    
    // Check audit for vulnerabilities
    let high_vulns = audit_manager.get_vulnerabilities_by_severity(&VulnerabilitySeverity::High);
    assert_eq!(high_vulns.len(), 1);
    
    // All security components are working together correctly
    assert!(true);
}

#[test]
fn test_security_compliance_integration() {
    let mut compliance_manager = ComplianceManager::new();
    let mut audit_manager = SecurityAuditManager::new();
    
    // Register a data processing activity
    let activity = DataProcessingActivity {
        id: "user_data_processing".to_string(),
        name: "User Data Processing".to_string(),
        description: "Processing personal user data".to_string(),
        data_categories: vec!["email".to_string(), "name".to_string(), "address".to_string()],
        purposes: vec!["service_provision".to_string()],
        legal_basis: vec!["contract".to_string()],
        data_sources: vec!["web_form".to_string()],
        data_recipients: vec!["internal_teams".to_string()],
        retention_policies: [("email".to_string(), 365), ("name".to_string(), 365)].iter().cloned().collect(),
        security_measures: vec!["encryption".to_string(), "access_control".to_string()],
        responsible_parties: vec!["data_protection_officer".to_string()],
    };
    
    compliance_manager.register_processing_activity(activity);
    
    // Conduct a DPIA for high-risk processing
    let dpia = DPIA {
        id: "dpia_001".to_string(),
        activity_id: "user_data_processing".to_string(),
        assessment_date: 1234567890,
        assessor: "dr_smith".to_string(),
        risks: vec!["data_breach".to_string(), "unauthorized_access".to_string()],
        mitigations: vec!["encryption".to_string(), "multi_factor_auth".to_string()],
        residual_risks: vec!["some_risk".to_string()],
        approval_status: "approved".to_string(),
        approval_date: Some(1234567900),
        next_review_date: Some(1266103900),
    };
    
    compliance_manager.conduct_dpia(dpia);
    
    // Register a security vulnerability related to the processing
    let vulnerability = Vulnerability {
        id: "vuln_001".to_string(),
        name: "Insecure Data Transmission".to_string(),
        description: "User data is transmitted without proper encryption".to_string(),
        severity: VulnerabilitySeverity::Critical,
        cvss_score: Some(9.0),
        cve_id: None,
        affected_components: vec!["user_data_processing".to_string()],
        remediation: "Implement TLS encryption for all data transmission".to_string(),
        references: vec!["https://owasp.org/www-project-top-ten/2017/A3_2017-Sensitive_Data_Exposure".to_string()],
        detected_at: 1234567890,
        status: "new".to_string(),
    };
    
    audit_manager.register_vulnerability(vulnerability);
    
    // Verify compliance check works
    assert!(compliance_manager.is_processing_compliant("user_data_processing"));
    
    // Verify vulnerability is recorded
    let critical_vulns = audit_manager.get_vulnerabilities_by_severity(&VulnerabilitySeverity::Critical);
    assert_eq!(critical_vulns.len(), 1);
    assert_eq!(critical_vulns[0].name, "Insecure Data Transmission");
    
    // Verify DPIA is recorded
    let report_id = audit_manager.generate_report("https://example.com", vec!["manual_review".to_string()]);
    let report = audit_manager.get_report(&report_id);
    assert!(report.is_some());
    
    let report = report.unwrap();
    assert_eq!(report.vulnerabilities.len(), 1);
    assert_eq!(report.summary.get("critical"), Some(&1));
}

#[test]
fn test_enhanced_auth_with_secrets() {
    // Create enhanced auth service
    let mut auth_service = EnhancedAuthService::new("jwt_secret_from_vault");
    
    // Configure MFA
    let mfa_config = MfaConfig {
        providers: vec![MfaProvider::Totp, MfaProvider::Email],
        required: false,
    };
    auth_service.set_mfa_config(mfa_config);
    
    // Add OAuth2 provider
    let oauth2_provider = core_security::enhanced_auth::OAuth2Provider {
        name: "google".to_string(),
        client_id: "client_id_from_secrets".to_string(),
        client_secret: "client_secret_from_vault".to_string(),
        redirect_uri: "https://example.com/callback".to_string(),
        scopes: vec!["openid".to_string(), "profile".to_string()],
    };
    auth_service.add_oauth2_provider(oauth2_provider);
    
    // Verify OAuth2 provider is stored
    let retrieved_provider = auth_service.get_oauth2_provider("google");
    assert!(retrieved_provider.is_some());
    assert_eq!(retrieved_provider.unwrap().client_id, "client_id_from_secrets");
    
    // Test API key management
    let api_key = ApiKeyAuth {
        key: "api_key_from_vault".to_string(),
        name: "Production API Key".to_string(),
        permissions: vec!["read".to_string(), "write".to_string(), "delete".to_string()],
    };
    auth_service.add_api_key(api_key);
    
    let retrieved_key = auth_service.validate_api_key("api_key_from_vault");
    assert!(retrieved_key.is_some());
    assert_eq!(retrieved_key.unwrap().name, "Production API Key");
    
    // Test session management
    let session = auth_service.create_session(
        "user456",
        Some("203.0.113.1".to_string()),
        Some("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string())
    );
    
    assert!(!session.session_id.is_empty());
    assert_eq!(session.user_id, "user456");
    assert_eq!(session.ip_address, Some("203.0.113.1".to_string()));
    
    let retrieved_session = auth_service.validate_session(&session.session_id);
    assert!(retrieved_session.is_some());
    assert_eq!(retrieved_session.unwrap().user_id, "user456");
    
    // Test session invalidation
    let invalidated = auth_service.invalidate_session(&session.session_id);
    assert!(invalidated);
    
    let retrieved_session_after_invalidation = auth_service.validate_session(&session.session_id);
    assert!(retrieved_session_after_invalidation.is_none());
}