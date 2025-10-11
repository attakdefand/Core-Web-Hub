//! Security headers module
//!
//! This module provides functionality for setting advanced security headers
//! to protect against common web vulnerabilities.

use axum::{
    http::HeaderValue,
    response::Response,
};

/// Security headers configuration
#[derive(Debug, Clone)]
pub struct SecurityHeadersConfig {
    /// X-Content-Type-Options header value (default: "nosniff")
    pub content_type_options: String,
    /// X-Frame-Options header value (default: "DENY")
    pub frame_options: String,
    /// X-XSS-Protection header value (default: "1; mode=block")
    pub xss_protection: String,
    /// Strict-Transport-Security header value (default: "max-age=31536000; includeSubDomains")
    pub hsts: String,
    /// Referrer-Policy header value (default: "no-referrer")
    pub referrer_policy: String,
    /// Content-Security-Policy header value
    pub csp: Option<String>,
    /// Permissions-Policy header value
    pub permissions_policy: Option<String>,
}

impl Default for SecurityHeadersConfig {
    fn default() -> Self {
        Self {
            content_type_options: "nosniff".to_string(),
            frame_options: "DENY".to_string(),
            xss_protection: "1; mode=block".to_string(),
            hsts: "max-age=31536000; includeSubDomains".to_string(),
            referrer_policy: "no-referrer".to_string(),
            csp: None,
            permissions_policy: None,
        }
    }
}

impl SecurityHeadersConfig {
    /// Create a new security headers configuration with default values
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set Content-Security-Policy header
    pub fn with_csp(mut self, csp: &str) -> Self {
        self.csp = Some(csp.to_string());
        self
    }
    
    /// Set Permissions-Policy header
    pub fn with_permissions_policy(mut self, policy: &str) -> Self {
        self.permissions_policy = Some(policy.to_string());
        self
    }
}

/// Apply security headers to a response
pub fn apply_security_headers(mut res: Response, config: &SecurityHeadersConfig) -> Response {
    let headers = res.headers_mut();
    
    // Set standard security headers
    if let Ok(value) = HeaderValue::from_str(&config.content_type_options) {
        headers.insert("X-Content-Type-Options", value);
    }
    
    if let Ok(value) = HeaderValue::from_str(&config.frame_options) {
        headers.insert("X-Frame-Options", value);
    }
    
    if let Ok(value) = HeaderValue::from_str(&config.xss_protection) {
        headers.insert("X-XSS-Protection", value);
    }
    
    if let Ok(value) = HeaderValue::from_str(&config.hsts) {
        headers.insert("Strict-Transport-Security", value);
    }
    
    if let Ok(value) = HeaderValue::from_str(&config.referrer_policy) {
        headers.insert("Referrer-Policy", value);
    }
    
    // Set optional headers if provided
    if let Some(csp) = &config.csp {
        if let Ok(value) = HeaderValue::from_str(csp) {
            headers.insert("Content-Security-Policy", value);
        }
    }
    
    if let Some(permissions_policy) = &config.permissions_policy {
        if let Ok(value) = HeaderValue::from_str(permissions_policy) {
            headers.insert("Permissions-Policy", value);
        }
    }
    
    res
}

/// Set basic security headers (backward compatibility)
pub fn set_security_headers(res: Response) -> Response {
    let config = SecurityHeadersConfig::new();
    apply_security_headers(res, &config)
}