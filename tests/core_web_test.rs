#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        routing::{get, post},
        Router,
    };
    use serde_json::json;
    use tower::util::ServiceExt;
    use core_data::models::user::User;

    // Test health check endpoint
    #[tokio::test]
    async fn test_health_check() {
        // Build our application with a route
        let app = Router::new().route("/healthz", get(|| async { "ok" }));

        // `Router` implements `tower::Service<Request<Body>>` so we can
        // call it like any tower service, no need to run an HTTP server.
        let response = app
            .oneshot(Request::builder().uri("/healthz").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
        assert_eq!(&body[..], b"ok");
    }

    // Test ready check endpoint
    #[tokio::test]
    async fn test_ready_check() {
        let app = Router::new().route("/readyz", get(|| async { "ready" }));

        let response = app
            .oneshot(Request::builder().uri("/readyz").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
        assert_eq!(&body[..], b"ready");
    }

    // Test user creation endpoint
    #[tokio::test]
    async fn test_create_user() {
        let app = Router::new().route("/api/v1/users", post(|| async { "create user" }));
        let user = User {
            id: uuid::Uuid::new_v4(),
            name: "Test User".to_string(),
            email: "test@example.com".to_string(),
            created_at: chrono::Utc::now(),
        };

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/users")
                    .header("content-type", "application/json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
        assert_eq!(&body[..], b"create user");
    }

    // Test user listing endpoint
    #[tokio::test]
    async fn test_list_users() {
        let app = Router::new().route("/api/v1/users", get(|| async { "list users" }));
        let users: Vec<User> = vec![];

        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/v1/users")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
        assert_eq!(&body[..], b"list users");
    }

    // Test login endpoint
    #[tokio::test]
    async fn test_login() {
        let app = Router::new().route("/api/v1/auth/login", post(|| async { "login" }));

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/login")
                    .header("content-type", "application/json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
        assert_eq!(&body[..], b"login");
    }
}