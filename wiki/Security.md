# Security

This document provides comprehensive information about security in Core Web, including authentication, authorization, data protection, and best practices.

## 🔐 Authentication

Core Web supports multiple authentication mechanisms to secure access to the application.

### JWT Authentication

JSON Web Tokens (JWT) provide stateless authentication:

#### Configuration

```toml
# config.toml
[auth.jwt]
secret = "your-jwt-secret-here"
expiry = "24h"
issuer = "core-web"
audience = "core-web-users"
algorithm = "HS256"
```

Environment variables:
```bash
JWT_SECRET=your-jwt-secret-here
JWT_EXPIRY=24h
JWT_ISSUER=core-web
JWT_AUDIENCE=core-web-users
```

#### Token Generation

```rust
use core_security::jwt::{JwtService, Claims};

let jwt_service = JwtService::new("your-secret-key");
let claims = Claims {
    sub: "user-id".to_string(),
    exp: chrono::Utc::now().timestamp() + 3600,
    iss: "core-web".to_string(),
    aud: "core-web-users".to_string(),
    // Custom claims
    role: "admin".to_string(),
};

let token = jwt_service.generate_token(claims)?;
```

#### Token Validation

```rust
use core_security::jwt::{JwtService, Validation};

let jwt_service = JwtService::new("your-secret-key");
let validation = Validation::new()
    .issuer("core-web")
    .audience("core-web-users");

let claims = jwt_service.validate_token(&token, &validation)?;
```

### API Key Authentication

API keys provide service-to-service authentication:

#### Configuration

```toml
[auth.api_key]
enabled = true
header_name = "X-API-Key"
key_length = 32
```

#### API Key Generation

```rust
use core_security::api_key::ApiKeyService;

let api_key_service = ApiKeyService::new();
let api_key = api_key_service.generate_key()?;
```

#### API Key Validation

```rust
use core_security::api_key::ApiKeyService;

let api_key_service = ApiKeyService::new();
if api_key_service.validate_key(&provided_key)? {
    // Key is valid
}
```

### OAuth2 Authentication

OAuth2 integration for third-party authentication:

#### Configuration

```toml
[auth.oauth2]
enabled = true

[auth.oauth2.providers.google]
client_id = "google-client-id"
client_secret = "google-client-secret"
redirect_uri = "http://localhost:8080/auth/google/callback"

[auth.oauth2.providers.github]
client_id = "github-client-id"
client_secret = "github-client-secret"
redirect_uri = "http://localhost:8080/auth/github/callback"
```

#### OAuth2 Flow

```rust
use core_security::oauth2::{OAuth2Service, Provider};

let oauth2_service = OAuth2Service::new();
let auth_url = oauth2_service.get_authorization_url(Provider::Google)?;

// After user authorization
let token = oauth2_service.exchange_code(Provider::Google, code).await?;
let user_info = oauth2_service.get_user_info(Provider::Google, &token).await?;
```

## 🔑 Authorization

Core Web implements flexible authorization mechanisms including RBAC and ABAC.

### Role-Based Access Control (RBAC)

#### Configuration

```toml
[auth.rbac]
enabled = true
default_role = "user"

[auth.rbac.roles]
admin = ["read", "write", "delete", "admin"]
user = ["read", "write"]
guest = ["read"]
```

#### Role Assignment

```rust
use core_security::rbac::{RbacService, Role};

let rbac_service = RbacService::new();
rbac_service.assign_role(user_id, Role::Admin)?;
```

#### Permission Checking

```rust
use core_security::rbac::{RbacService, Permission};

let rbac_service = RbacService::new();
if rbac_service.has_permission(user_id, Permission::Delete)? {
    // User can delete
}
```

### Attribute-Based Access Control (ABAC)

#### Configuration

```toml
[auth.abac]
enabled = true
policy_file = "configs/policies.cedar"
```

#### Policy Definition

```cedar
// configs/policies.cedar
permit (
    principal,
    action == Action::"read",
    resource
) when {
    resource.owner == principal
};

forbid (
    principal,
    action,
    resource
) when {
    resource.is_archived == true
};
```

#### Policy Evaluation

```rust
use core_security::abac::{AbacService, Request};

let abac_service = AbacService::new();
let request = Request {
    principal: user_id.to_string(),
    action: "read".to_string(),
    resource: resource_id.to_string(),
    context: serde_json::json!({
        "ip_address": "192.168.1.1",
        "time_of_day": "business_hours"
    }),
};

if abac_service.is_authorized(&request)? {
    // Access granted
}
```

## 🛡️ Transport Security

Core Web implements various transport security measures.

### TLS Configuration

#### Basic TLS

```toml
[server.tls]
enabled = true
cert_path = "/path/to/cert.pem"
key_path = "/path/to/key.pem"
```

#### Advanced TLS

```toml
[server.tls]
enabled = true
cert_path = "/path/to/cert.pem"
key_path = "/path/to/key.pem"

# TLS versions
min_version = "TLS1.2"
max_version = "TLS1.3"

# Cipher suites
cipher_suites = [
    "TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384",
    "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256"
]

# Client authentication
client_auth = "require"
client_ca_path = "/path/to/client-ca.pem"
```

### HTTP Security Headers

Core Web automatically adds security headers:

#### HSTS (HTTP Strict Transport Security)

```toml
[security.headers.hsts]
enabled = true
max_age = 31536000  # 1 year
include_subdomains = true
preload = true
```

#### CSP (Content Security Policy)

```toml
[security.headers.csp]
enabled = true
policy = "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'"
```

#### CORS (Cross-Origin Resource Sharing)

```toml
[security.headers.cors]
enabled = true
allowed_origins = ["https://app.example.com"]
allowed_methods = ["GET", "POST", "PUT", "DELETE"]
allowed_headers = ["Content-Type", "Authorization"]
exposed_headers = ["X-Custom-Header"]
max_age = 86400
credentials = false
```

#### CSRF Protection

```toml
[security.csrf]
enabled = true
cookie_name = "csrf-token"
header_name = "X-CSRF-Token"
```

## 🔒 Data Protection

Core Web implements data protection at rest and in transit.

### Encryption

#### Field-Level Encryption

```rust
use core_security::encryption::{EncryptionService, Encrypted};

let encryption_service = EncryptionService::new("master-key");
let sensitive_data = "secret information";
let encrypted: Encrypted<String> = encryption_service.encrypt(sensitive_data)?;
```

#### Database Encryption

```toml
[security.encryption.database]
enabled = true
key_provider = "aws-kms"
key_id = "arn:aws:kms:us-west-2:123456789012:key/12345678-1234-1234-1234-123456789012"
```

### Hashing

#### Password Hashing

```rust
use core_security::hashing::{PasswordHasher, Argon2};

let hasher = PasswordHasher::new(Argon2::default());
let hash = hasher.hash_password("user-password")?;
let is_valid = hasher.verify_password("user-password", &hash)?;
```

#### Data Integrity

```rust
use core_security::hashing::HmacSha256;

let hmac = HmacSha256::new("secret-key");
let signature = hmac.sign("data-to-sign");
let is_valid = hmac.verify("data-to-sign", &signature);
```

## 🕵️ Security Monitoring

Core Web includes security monitoring capabilities.

### Audit Logging

#### Configuration

```toml
[security.audit]
enabled = true
log_level = "info"
format = "json"
file_path = "/var/log/core-web-audit.log"
```

#### Audit Events

```rust
use core_security::audit::{AuditLogger, AuditEvent};

let audit_logger = AuditLogger::new();
let event = AuditEvent::new(
    "user_login",
    user_id,
    serde_json::json!({
        "ip_address": "192.168.1.1",
        "user_agent": "Mozilla/5.0...",
        "success": true
    })
);

audit_logger.log(event).await?;
```

### Intrusion Detection

#### Configuration

```toml
[security.intrusion_detection]
enabled = true
threshold = 10
window = "1m"
ban_duration = "1h"
```

#### Failed Login Monitoring

```rust
use core_security::intrusion::IntrusionDetector;

let intrusion_detector = IntrusionDetector::new();
intrusion_detector.record_failed_login(ip_address).await?;

if intrusion_detector.is_banned(ip_address).await? {
    // IP is banned
}
```

## 🔐 Secret Management

Core Web supports various secret management solutions.

### Environment Variables

```bash
# Database credentials
DATABASE_URL=mysql://user:$(VAULT_PASSWORD)@localhost:3306/appdb

# JWT secret
JWT_SECRET=$(openssl rand -hex 32)

# API keys
API_KEY_1=$(openssl rand -hex 16)
```

### HashiCorp Vault Integration

#### Configuration

```toml
[secrets.vault]
enabled = true
address = "https://vault.example.com"
token = "vault-token"

[secrets.vault.secrets]
jwt_secret = "secret/core-web/jwt-secret"
database_url = "secret/core-web/database-url"
```

#### Usage

```rust
use core_security::secrets::SecretManager;

let secret_manager = SecretManager::new();
let jwt_secret = secret_manager.get_secret("jwt_secret").await?;
```

### AWS Secrets Manager Integration

#### Configuration

```toml
[secrets.aws]
enabled = true
region = "us-west-2"

[secrets.aws.secrets]
jwt_secret = "core-web/jwt-secret"
database_url = "core-web/database-url"
```

## 🛡️ Input Validation

Core Web implements comprehensive input validation.

### Data Validation

#### Struct Validation

```rust
use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

#[derive(Debug, Deserialize, Serialize, Validate)]
struct CreateUserRequest {
    #[validate(length(min = 1, max = 100))]
    name: String,
    
    #[validate(email)]
    email: String,
    
    #[validate(length(min = 8))]
    password: String,
    
    #[validate(custom = "validate_age")]
    age: u8,
}

fn validate_age(age: u8) -> Result<(), ValidationError> {
    if age < 18 {
        return Err(ValidationError::new("must_be_adult"));
    }
    Ok(())
}
```

#### Validation Middleware

```rust
use core_security::validation::ValidationMiddleware;

let validation_middleware = ValidationMiddleware::new();
let is_valid = validation_middleware.validate(&request_data)?;
```

### Sanitization

#### HTML Sanitization

```rust
use core_security::sanitization::HtmlSanitizer;

let sanitizer = HtmlSanitizer::new();
let clean_html = sanitizer.sanitize(user_input_html);
```

#### SQL Injection Prevention

```rust
use sqlx::query;

// Use parameterized queries to prevent SQL injection
let user = query!("SELECT * FROM users WHERE id = ?", user_id)
    .fetch_one(&pool)
    .await?;
```

## 🧪 Security Testing

Core Web includes security testing capabilities.

### Vulnerability Scanning

#### Dependency Scanning

```bash
# Scan for vulnerable dependencies
cargo audit

# Check for outdated dependencies
cargo outdated
```

#### Container Scanning

```bash
# Scan Docker images for vulnerabilities
docker scan core-web:latest
```

### Penetration Testing

#### Configuration for Testing

```toml
[security.testing]
enabled = true
allow_test_endpoints = true
log_security_events = true
```

#### Security Test Endpoints

```rust
// Test endpoint for security scanning
#[get("/security/test")]
async fn security_test() -> impl Reply {
    // Only available in testing mode
    "Security test endpoint"
}
```

## 🔧 Security Best Practices

### Secure Coding Practices

#### Input Validation

```rust
// Always validate input
#[derive(Validate)]
struct UserInput {
    #[validate(length(min = 1, max = 100))]
    name: String,
}

// Validate before processing
if let Err(errors) = input.validate() {
    return Err(ValidationError::from(errors));
}
```

#### Error Handling

```rust
// Don't expose internal errors
match operation() {
    Ok(result) => Ok(result),
    Err(e) => {
        // Log detailed error internally
        error!("Operation failed: {:?}", e);
        // Return generic error to client
        Err(ApplicationError::InternalError)
    }
}
```

#### Secure Defaults

```toml
# Security-focused defaults
[security]
tls_min_version = "TLS1.2"
disable_http = true
require_https = true
```

### Regular Security Updates

#### Dependency Updates

```bash
# Update dependencies regularly
cargo update

# Check for security advisories
cargo audit
```

#### Security Patching

```bash
# Apply security patches
git pull origin main
cargo build --release
```

## 📊 Compliance

Core Web helps meet various compliance requirements.

### GDPR Compliance

#### Data Protection

```toml
[compliance.gdpr]
data_retention_period = "365d"
right_to_erasure = true
data_portability = true
```

#### Privacy Controls

```rust
use core_security::privacy::PrivacyController;

let privacy_controller = PrivacyController::new();
privacy_controller.handle_data_access_request(user_id).await?;
privacy_controller.handle_data_erasure_request(user_id).await?;
```

### HIPAA Compliance

#### Healthcare Data Protection

```toml
[compliance.hipaa]
encryption_at_rest = true
audit_logging = true
access_control = true
```

### SOC 2 Compliance

#### Security Controls

```toml
[compliance.soc2]
security_policies = true
incident_response = true
change_management = true
```

## 🆘 Incident Response

Core Web includes incident response capabilities.

### Security Incident Handling

#### Configuration

```toml
[security.incident_response]
enabled = true
notification_emails = ["security@example.com"]
webhook_url = "https://hooks.slack.com/services/YOUR/SLACK/WEBHOOK"
```

#### Incident Reporting

```rust
use core_security::incident::{IncidentReporter, SecurityIncident};

let incident_reporter = IncidentReporter::new();
let incident = SecurityIncident::new(
    "unauthorized_access",
    "Unauthorized access attempt detected",
    serde_json::json!({
        "ip_address": "192.168.1.100",
        "user_id": "user-123",
        "timestamp": "2023-01-01T00:00:00Z"
    })
);

incident_reporter.report(incident).await?;
```

## 📚 Next Steps

To learn more about security in Core Web:

1. Review the [Configuration](Configuration.md) documentation for security settings
2. Check the [Deployment](Deployment.md) guides for production security setup
3. Explore the [Monitoring](Monitoring.md) documentation for security monitoring
4. Learn about [Secret Management](#) best practices
5. Review the [Compliance](#) requirements for your industry