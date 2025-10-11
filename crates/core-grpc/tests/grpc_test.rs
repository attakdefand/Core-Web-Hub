#[cfg(test)]
mod tests {
    use core_grpc::pb::core::*;

    #[test]
    fn test_user_struct_creation() {
        let user = User {
            id: "123".to_string(),
            name: "Test User".to_string(),
            email: "test@example.com".to_string(),
            created_at: "2023-01-01T00:00:00Z".to_string(),
        };
        assert_eq!(user.id, "123");
        assert_eq!(user.name, "Test User");
        assert_eq!(user.email, "test@example.com");
    }

    #[test]
    fn test_get_user_request() {
        let request = GetUserRequest {
            id: "123".to_string(),
        };
        assert_eq!(request.id, "123");
    }

    #[test]
    fn test_create_user_request() {
        let request = CreateUserRequest {
            name: "Test User".to_string(),
            email: "test@example.com".to_string(),
        };
        assert_eq!(request.name, "Test User");
        assert_eq!(request.email, "test@example.com");
    }

    #[test]
    fn test_update_user_request() {
        let request = UpdateUserRequest {
            id: "123".to_string(),
            name: Some("Updated User".to_string()),
            email: Some("updated@example.com".to_string()),
        };
        assert_eq!(request.id, "123");
        assert_eq!(request.name, Some("Updated User".to_string()));
        assert_eq!(request.email, Some("updated@example.com".to_string()));
    }

    #[test]
    fn test_delete_user_request() {
        let request = DeleteUserRequest {
            id: "123".to_string(),
        };
        assert_eq!(request.id, "123");
    }

    #[test]
    fn test_list_users_request() {
        let request = ListUsersRequest {
            page: 1,
            limit: 10,
        };
        assert_eq!(request.page, 1);
        assert_eq!(request.limit, 10);
    }

    #[test]
    fn test_ping_request_response() {
        let request = PingReq {};
        let response = PingRes {
            msg: "pong".to_string(),
        };
        assert_eq!(response.msg, "pong");
    }
}