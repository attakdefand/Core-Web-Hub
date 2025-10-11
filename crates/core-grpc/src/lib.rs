// Placeholder for generated protobuf code
// This will be populated when protoc is available
pub mod pb {
    // Empty module as placeholder
    pub mod core {
        // Placeholder structs to allow compilation
        #[derive(Debug, Clone)]
        pub struct User {
            pub id: String,
            pub name: String,
            pub email: String,
            pub created_at: String,
        }
        
        #[derive(Debug, Clone)]
        pub struct GetUserRequest {
            pub id: String,
        }
        
        #[derive(Debug, Clone)]
        pub struct GetUserResponse {
            pub user: Option<User>,
            pub found: bool,
        }
        
        #[derive(Debug, Clone)]
        pub struct CreateUserRequest {
            pub name: String,
            pub email: String,
        }
        
        #[derive(Debug, Clone)]
        pub struct CreateUserResponse {
            pub user: Option<User>,
            pub success: bool,
        }
        
        #[derive(Debug, Clone)]
        pub struct UpdateUserRequest {
            pub id: String,
            pub name: Option<String>,
            pub email: Option<String>,
        }
        
        #[derive(Debug, Clone)]
        pub struct UpdateUserResponse {
            pub user: Option<User>,
            pub success: bool,
        }
        
        #[derive(Debug, Clone)]
        pub struct DeleteUserRequest {
            pub id: String,
        }
        
        #[derive(Debug, Clone)]
        pub struct DeleteUserResponse {
            pub success: bool,
        }
        
        #[derive(Debug, Clone)]
        pub struct ListUsersRequest {
            pub page: i32,
            pub limit: i32,
        }
        
        #[derive(Debug, Clone)]
        pub struct ListUsersResponse {
            pub users: Vec<User>,
            pub total: i32,
            pub has_more: bool,
        }
        
        #[derive(Debug, Clone)]
        pub struct PingReq {}
        
        #[derive(Debug, Clone)]
        pub struct PingRes {
            pub msg: String,
        }
        
        // Service traits
        #[async_trait::async_trait]
        pub trait UserService {
            async fn get_user(&self, request: GetUserRequest) -> Result<GetUserResponse, tonic::Status>;
            async fn create_user(&self, request: CreateUserRequest) -> Result<CreateUserResponse, tonic::Status>;
            async fn update_user(&self, request: UpdateUserRequest) -> Result<UpdateUserResponse, tonic::Status>;
            async fn delete_user(&self, request: DeleteUserRequest) -> Result<DeleteUserResponse, tonic::Status>;
            async fn list_users(&self, request: ListUsersRequest) -> Result<ListUsersResponse, tonic::Status>;
        }
        
        #[async_trait::async_trait]
        pub trait Health {
            async fn ping(&self, request: PingReq) -> Result<PingRes, tonic::Status>;
        }
    }
}
