use axum::{
    routing::{get, post},
    Router,
};
use core_data::{
    mysql::{make_pool, UserRepository},
    models::user::{CreateUserRequest, UpdateUserRequest},
};
use core_security::{JwtService, auth::AuthenticatedUser};
use core_observability;
use core_sdk_gen;
use core_performance::{optimizer, profiler};  // Add performance imports
use std::{net::SocketAddr};
use tracing::{info, instrument};

// Conditionally compile HTTP/3 support
#[cfg(feature = "http3")]
mod http3;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize observability with full OpenTelemetry support
    core_observability::init();

    // Start CPU profiling if enabled
    #[cfg(feature = "pprof")]
    profiler::start_cpu_profiling(30)?; // Profile for 30 seconds
    
    // Apply performance optimizations
    let optimization_config = optimizer::OptimizationConfig::default();
    optimizer::apply_optimizations(&optimization_config);
    
    // Optimize database queries
    optimizer::optimize_database_queries();
    
    // Optimize HTTP responses
    optimizer::optimize_http_responses();

    // Database connection
    let database_url = std::env::var("DATABASE_URL").unwrap_or("mysql://user:password@localhost:3306/mydb".to_string());
    let pool = make_pool(&database_url).await?;
    let user_repo = UserRepository::new(pool);
    
    // JWT service
    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or("my_secret_key".to_string());
    let _jwt_service = JwtService::new(&jwt_secret);

    // Set up metrics endpoint
    let metrics_app = Router::new()
        .route("/metrics", get(serve_metrics));

    // Main application routes
    let app = Router::new()
        .route("/healthz", get(health_check))
        .route("/readyz", get(ready_check))
        .route("/api/v1/users", 
            get(list_users)
            .post(create_user))
        .route("/api/v1/users/:id", 
            get(get_user)
            .put(update_user)
            .delete(delete_user))
        .route("/api/v1/auth/login", post(login))
        .route("/health", get(advanced_health_check))
        .route("/sdk/generate", post(generate_sdk))
        .route("/docs/generate", post(generate_docs))
        .with_state(user_repo);

    // Start metrics server on a separate port
    tokio::spawn(async move {
        let metrics_addr: SocketAddr = "0.0.0.0:8081".parse().unwrap();
        info!(%metrics_addr, "Metrics server listening");
        axum::Server::bind(&metrics_addr)
            .serve(metrics_app.into_make_service())
            .await
            .unwrap();
    });

    // Start HTTP/3 server if enabled
    #[cfg(feature = "http3")]
    {
        use http3::{Http3Config, Http3Server};
        
        // Generate development certificates if they don't exist
        let (cert_pem, key_pem) = http3::generate_dev_certs()?;
        
        // Write certificates to temporary files
        tokio::fs::write("cert.pem", &cert_pem).await?;
        tokio::fs::write("key.pem", &key_pem).await?;
        
        let http3_config = Http3Config {
            bind_addr: "0.0.0.0:4433".parse()?,
            cert_path: "cert.pem".to_string(),
            key_path: "key.pem".to_string(),
        };
        
        let http3_server = Http3Server::new(http3_config);
        let http3_app = app.clone();
        
        tokio::spawn(async move {
            if let Err(e) = http3_server.start(http3_app).await {
                eprintln!("HTTP/3 server error: {}", e);
            }
        });
        
        info!("HTTP/3 server listening on https://0.0.0.0:4433");
    }

    let addr: SocketAddr = "0.0.0.0:8080".parse()?;
    info!(%addr, "core-web listening");
    axum::Server::bind(&addr).serve(app.into_make_service()).await?;
    Ok(())
}

#[instrument]
async fn health_check() -> &'static str {
    core_observability::log_http_request("GET", "/healthz", 200);
    "ok"
}

#[instrument]
async fn ready_check() -> &'static str {
    core_observability::log_http_request("GET", "/readyz", 200);
    "ready"
}

// Advanced health check endpoint with detailed component status
#[instrument]
async fn advanced_health_check() -> axum::Json<serde_json::Value> {
    let health_status = core_observability::health_check();
    core_observability::log_http_request("GET", "/health", 200);
    axum::Json(health_status)
}

// Metrics endpoint for Prometheus scraping
#[instrument]
async fn serve_metrics() -> String {
    // In a real implementation, this would serve the Prometheus metrics
    core_observability::log_http_request("GET", "/metrics", 200);
    
    // Record a metric for the metrics endpoint being called
    core_observability::record_counter("metrics_requests_total", 1, &[]);
    
    "# HELP http_requests_total Total HTTP requests\n# TYPE http_requests_total counter\nhttp_requests_total 42\n".to_string()
}

async fn list_users(
    _user: AuthenticatedUser,
    axum::extract::State(user_repo): axum::extract::State<UserRepository>,
) -> Result<axum::Json<Vec<core_data::models::user::User>>, axum::http::StatusCode> {
    // Start a trace for this operation
    let _trace_ctx = core_observability::start_trace("list_users");
    
    match user_repo.find_all().await {
        Ok(users) => {
            core_observability::log_http_request("GET", "/api/v1/users", 200);
            // Record metrics
            core_observability::record_gauge("active_users", users.len() as f64, &[("endpoint", "list_users")]);
            Ok(axum::Json(users))
        },
        Err(_) => {
            core_observability::log_error("Failed to fetch users");
            Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn create_user(
    _user: AuthenticatedUser,
    axum::extract::State(user_repo): axum::extract::State<UserRepository>,
    axum::Json(payload): axum::Json<CreateUserRequest>,
) -> Result<axum::Json<core_data::models::user::User>, axum::http::StatusCode> {
    // Start a trace for this operation
    let _trace_ctx = core_observability::start_trace("create_user");
    core_observability::add_trace_attribute("user_name", &payload.name);
    
    match user_repo.create(payload).await {
        Ok(user) => {
            core_observability::log_http_request("POST", "/api/v1/users", 201);
            // Record metrics
            core_observability::record_counter("users_created_total", 1, &[("method", "create_user")]);
            Ok(axum::Json(user))
        },
        Err(_) => {
            core_observability::log_error("Failed to create user");
            Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn get_user(
    _user: AuthenticatedUser,
    axum::extract::State(user_repo): axum::extract::State<UserRepository>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<axum::Json<core_data::models::user::User>, axum::http::StatusCode> {
    // Start a trace for this operation
    let _trace_ctx = core_observability::start_trace("get_user");
    core_observability::add_trace_attribute("user_id", &id);
    
    match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => {
            match user_repo.find_by_id(uuid).await {
                Ok(Some(user)) => {
                    core_observability::log_http_request("GET", "/api/v1/users/:id", 200);
                    Ok(axum::Json(user))
                },
                Ok(None) => {
                    core_observability::log_http_request("GET", "/api/v1/users/:id", 404);
                    Err(axum::http::StatusCode::NOT_FOUND)
                },
                Err(_) => {
                    core_observability::log_error("Failed to fetch user");
                    Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
                }
            }
        },
        Err(_) => {
            core_observability::log_http_request("GET", "/api/v1/users/:id", 400);
            Err(axum::http::StatusCode::BAD_REQUEST)
        }
    }
}

async fn update_user(
    _user: AuthenticatedUser,
    axum::extract::State(user_repo): axum::extract::State<UserRepository>,
    axum::extract::Path(id): axum::extract::Path<String>,
    axum::Json(payload): axum::Json<UpdateUserRequest>,
) -> Result<axum::Json<core_data::models::user::User>, axum::http::StatusCode> {
    // Start a trace for this operation
    let _trace_ctx = core_observability::start_trace("update_user");
    core_observability::add_trace_attribute("user_id", &id);
    
    match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => {
            match user_repo.update(uuid, payload).await {
                Ok(Some(user)) => {
                    core_observability::log_http_request("PUT", "/api/v1/users/:id", 200);
                    // Record metrics
                    core_observability::record_counter("users_updated_total", 1, &[("method", "update_user")]);
                    Ok(axum::Json(user))
                },
                Ok(None) => {
                    core_observability::log_http_request("PUT", "/api/v1/users/:id", 404);
                    Err(axum::http::StatusCode::NOT_FOUND)
                },
                Err(_) => {
                    core_observability::log_error("Failed to update user");
                    Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
                }
            }
        },
        Err(_) => {
            core_observability::log_http_request("PUT", "/api/v1/users/:id", 400);
            Err(axum::http::StatusCode::BAD_REQUEST)
        }
    }
}

async fn delete_user(
    _user: AuthenticatedUser,
    axum::extract::State(user_repo): axum::extract::State<UserRepository>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<axum::Json<serde_json::Value>, axum::http::StatusCode> {
    // Start a trace for this operation
    let _trace_ctx = core_observability::start_trace("delete_user");
    core_observability::add_trace_attribute("user_id", &id);
    
    match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => {
            match user_repo.delete(uuid).await {
                Ok(true) => {
                    core_observability::log_http_request("DELETE", "/api/v1/users/:id", 200);
                    let response = serde_json::json!({"message": "User deleted successfully"});
                    // Record metrics
                    core_observability::record_counter("users_deleted_total", 1, &[("method", "delete_user")]);
                    Ok(axum::Json(response))
                },
                Ok(false) => {
                    core_observability::log_http_request("DELETE", "/api/v1/users/:id", 404);
                    Err(axum::http::StatusCode::NOT_FOUND)
                },
                Err(_) => {
                    core_observability::log_error("Failed to delete user");
                    Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
                }
            }
        },
        Err(_) => {
            core_observability::log_http_request("DELETE", "/api/v1/users/:id", 400);
            Err(axum::http::StatusCode::BAD_REQUEST)
        }
    }
}

// Handler for generating SDKs
async fn generate_sdk(
    _user: AuthenticatedUser,
    axum::Json(payload): axum::Json<serde_json::Value>,
    ) -> Result<axum::Json<serde_json::Value>, axum::http::StatusCode> {
    // Extract parameters from payload
    let sdk_type = payload.get("type").and_then(|v| v.as_str()).unwrap_or("rest");
    let output_dir = payload.get("output_dir").and_then(|v| v.as_str()).unwrap_or("./sdk");
    
    match sdk_type {
        "rest" => {
            // Generate REST SDK
            match core_sdk_gen::rest_sdk::generate_rest_sdk("./openapi/core.yaml", output_dir) {
                Ok(_) => {
                    let response = serde_json::json!({"status": "success", "message": "REST SDK generated successfully"});
                    Ok(axum::Json(response))
                },
                Err(e) => {
                    eprintln!("Failed to generate REST SDK: {}", e);
                    Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
                }
            }
        },
        "grpc" => {
            // Generate gRPC SDK
            match core_sdk_gen::grpc_sdk::generate_grpc_sdk("./proto/core.proto", output_dir) {
                Ok(_) => {
                    let response = serde_json::json!({"status": "success", "message": "gRPC SDK generated successfully"});
                    Ok(axum::Json(response))
                },
                Err(e) => {
                    eprintln!("Failed to generate gRPC SDK: {}", e);
                    Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
                }
            }
        },
        "mobile" => {
            // Extract mobile platform
            let platform = payload.get("platform").and_then(|v| v.as_str()).unwrap_or("ios");
            let package_name = payload.get("package_name").and_then(|v| v.as_str()).unwrap_or(
                if platform == "ios" { "CoreWebSDK" } else { "com.coreweb.sdk" }
            );
            
            match platform {
                "ios" => {
                    let config = core_sdk_gen::mobile_sdk::MobileSdkConfig {
                        platform: core_sdk_gen::mobile_sdk::MobilePlatform::Ios,
                        output_dir: output_dir.to_string(),
                        package_name: package_name.to_string(),
                        version: "1.0.0".to_string(),
                        options: std::collections::HashMap::new(),
                    };
                    
                    match core_sdk_gen::mobile_sdk::ios_sdk::generate_ios_sdk("./openapi/core.yaml", &config) {
                        Ok(_) => {
                            let response = serde_json::json!({"status": "success", "message": "iOS SDK generated successfully"});
                            Ok(axum::Json(response))
                        },
                        Err(e) => {
                            eprintln!("Failed to generate iOS SDK: {}", e);
                            Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
                        }
                    }
                },
                "android" => {
                    let config = core_sdk_gen::mobile_sdk::MobileSdkConfig {
                        platform: core_sdk_gen::mobile_sdk::MobilePlatform::Android,
                        output_dir: output_dir.to_string(),
                        package_name: package_name.to_string(),
                        version: "1.0.0".to_string(),
                        options: std::collections::HashMap::new(),
                    };
                    
                    match core_sdk_gen::mobile_sdk::android_sdk::generate_android_sdk("./openapi/core.yaml", &config) {
                        Ok(_) => {
                            let response = serde_json::json!({"status": "success", "message": "Android SDK generated successfully"});
                            Ok(axum::Json(response))
                        },
                        Err(e) => {
                            eprintln!("Failed to generate Android SDK: {}", e);
                            Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
                        }
                    }
                },
                _ => {
                    let response = serde_json::json!({"status": "error", "message": "Invalid mobile platform. Use 'ios' or 'android'"});
                    Ok(axum::Json(response))
                }
            }
        },
        _ => {
            let response = serde_json::json!({"status": "error", "message": "Invalid SDK type"});
            Ok(axum::Json(response))
        }
    }
}

// Handler for generating API documentation
async fn generate_docs(
    _user: AuthenticatedUser,
    axum::Json(payload): axum::Json<serde_json::Value>,
) -> Result<axum::Json<serde_json::Value>, axum::http::StatusCode> {
    // Extract parameters from payload
    let output_dir = payload.get("output_dir").and_then(|v| v.as_str()).unwrap_or("./docs");
    
    // Generate API documentation
    match core_sdk_gen::api_docs::generate_api_docs("./openapi/core.yaml", output_dir) {
        Ok(_) => {
            let response = serde_json::json!({"status": "success", "message": "API documentation generated successfully"});
            Ok(axum::Json(response))
        },
        Err(e) => {
            eprintln!("Failed to generate API documentation: {}", e);
            Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[instrument]
async fn login(
    axum::Json(payload): axum::Json<serde_json::Value>,
) -> Result<axum::Json<serde_json::Value>, axum::http::StatusCode> {
    // This is a simplified login implementation for demo purposes
    // In a real application, you would validate credentials against a database
    let user_id = payload.get("user_id").and_then(|v| v.as_str()).unwrap_or("default_user");
    let role = payload.get("role").and_then(|v| v.as_str()).unwrap_or("user");
    
    let jwt_service = JwtService::new("my_secret_key");
    match jwt_service.generate_token(user_id, role) {
        Ok(token) => {
            core_observability::log_http_request("POST", "/api/v1/auth/login", 200);
            let response = serde_json::json!({"token": token});
            Ok(axum::Json(response))
        },
        Err(_) => {
            core_observability::log_error("Failed to generate token");
            Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}