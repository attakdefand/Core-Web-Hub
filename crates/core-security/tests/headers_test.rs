use core_security::headers::{SecurityHeadersConfig, apply_security_headers, set_security_headers};
use axum::{
    response::Response,
    response::IntoResponse,
};

#[test]
fn test_security_headers_config_default() {
    let config = SecurityHeadersConfig::new();
    
    assert_eq!(config.content_type_options, "nosniff");
    assert_eq!(config.frame_options, "DENY");
    assert_eq!(config.xss_protection, "1; mode=block");
    assert_eq!(config.hsts, "max-age=31536000; includeSubDomains");
    assert_eq!(config.referrer_policy, "no-referrer");
    assert_eq!(config.csp, None);
    assert_eq!(config.permissions_policy, None);
}

#[test]
fn test_security_headers_config_builder() {
    let config = SecurityHeadersConfig::new()
        .with_csp("default-src 'self'")
        .with_permissions_policy("geolocation=()");
    
    assert_eq!(config.csp, Some("default-src 'self'".to_string()));
    assert_eq!(config.permissions_policy, Some("geolocation=()".to_string()));
}

#[test]
fn test_apply_security_headers() {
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
        headers.get("X-Frame-Options").unwrap(),
        "DENY"
    );
    
    assert_eq!(
        headers.get("X-XSS-Protection").unwrap(),
        "1; mode=block"
    );
    
    assert_eq!(
        headers.get("Strict-Transport-Security").unwrap(),
        "max-age=31536000; includeSubDomains"
    );
    
    assert_eq!(
        headers.get("Referrer-Policy").unwrap(),
        "no-referrer"
    );
    
    assert_eq!(
        headers.get("Content-Security-Policy").unwrap(),
        "default-src 'self'"
    );
    
    assert_eq!(
        headers.get("Permissions-Policy").unwrap(),
        "geolocation=()"
    );
}

#[test]
fn test_backward_compatibility() {
    let response: Response = "test".into_response();
    let response_with_headers = set_security_headers(response);
    
    let headers = response_with_headers.headers();
    
    assert_eq!(
        headers.get("X-Content-Type-Options").unwrap(),
        "nosniff"
    );
}