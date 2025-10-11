#[cfg(test)]
mod tests {
    use core_security::{JwtService, rbac};

    // Test JWT service creation
    #[test]
    fn test_jwt_service_creation() {
        let jwt_service = JwtService::new("test_secret");
        assert!(true); // If we get here, the service was created successfully
    }

    // Test JWT token generation
    #[test]
    fn test_jwt_token_generation() {
        let jwt_service = JwtService::new("test_secret");
        let token_result = jwt_service.generate_token("user123", "admin");
        assert!(token_result.is_ok());
    }

    // Test JWT token validation
    #[test]
    fn test_jwt_token_validation() {
        let jwt_service = JwtService::new("test_secret");
        let token_result = jwt_service.generate_token("user123", "admin");
        assert!(token_result.is_ok());
        
        let token = token_result.unwrap();
        let validation_result = jwt_service.validate_token(&token);
        assert!(validation_result.is_ok());
    }

    // Test RBAC allow function
    #[test]
    fn test_rbac_allow() {
        let result = rbac::allow("admin", "read", "users");
        assert_eq!(result, true);
    }
}