//! Project-level integration tests for machine learning capabilities

use core_ml::{
    MlConfig, MlManager, ModelType,
    UserBehaviorModel, PerformanceOptimizer
};

#[tokio::test]
async fn test_ml_integration_with_analytics() {
    // Test that ML components can integrate with the existing analytics system
    
    // Create ML configuration for analytics integration
    let config = MlConfig {
        model_type: ModelType::AnomalyDetection,
        data_source: "clickhouse://analytics".to_string(),
        update_interval: 300, // 5 minutes
        confidence_threshold: 0.9,
    };
    
    let ml_manager = MlManager::new(config);
    
    // In a real implementation, this would connect to the actual analytics system
    // For now, we'll just verify the components can be created and used
    
    assert_eq!(ml_manager.config.data_source, "clickhouse://analytics");
    assert_eq!(ml_manager.config.update_interval, 300);
    assert_eq!(ml_manager.config.confidence_threshold, 0.9);
}

#[tokio::test]
async fn test_user_behavior_modeling() {
    // Test user behavior modeling capabilities
    
    let behavior_model = UserBehaviorModel::new();
    
    // Test with sample user data that might come from the analytics system
    let user_data = serde_json::json!({
        "user_id": "test_user_001",
        "sessions": [
            {"start": "2023-01-01T10:00:00Z", "duration": 1200},
            {"start": "2023-01-01T14:00:00Z", "duration": 1800},
            {"start": "2023-01-02T09:00:00Z", "duration": 900}
        ],
        "actions": ["login", "view_dashboard", "view_reports", "logout"],
        "features_used": ["dashboard", "reports", "analytics"]
    });
    
    let analysis = behavior_model.analyze_behavior(user_data).await;
    assert!(analysis.is_ok());
    
    let result = analysis.unwrap();
    assert!(result["patterns"].as_array().is_some());
}

#[tokio::test]
async fn test_performance_optimization_recommendations() {
    // Test performance optimization capabilities
    
    let optimizer = PerformanceOptimizer::new();
    
    // Test with sample performance metrics
    let metrics = serde_json::json!({
        "period": "2023-01-01T00:00:00Z/2023-01-01T01:00:00Z",
        "metrics": {
            "cpu": {"avg": 75.5, "max": 95.2, "min": 45.0},
            "memory": {"avg": 1024, "max": 1536, "min": 768},
            "disk_io": {"read_ops": 1200, "write_ops": 800},
            "network": {"inbound_mbps": 25.5, "outbound_mbps": 18.3},
            "response_time": {"avg_ms": 120, "p95_ms": 250, "p99_ms": 400},
            "error_rate": 0.015
        }
    });
    
    let recommendations = optimizer.analyze_performance(metrics).await;
    assert!(recommendations.is_ok());
    
    let recs = recommendations.unwrap();
    assert!(!recs.is_empty());
    
    // Should have recommendations for high CPU usage
    assert!(recs.iter().any(|r| r.to_lowercase().contains("cpu") || r.to_lowercase().contains("worker")));
}

#[tokio::test]
async fn test_predictive_analytics() {
    // Test predictive analytics capabilities
    
    let config = MlConfig {
        model_type: ModelType::LinearRegression,
        data_source: "predictive_analytics".to_string(),
        update_interval: 3600, // 1 hour
        confidence_threshold: 0.8,
    };
    
    let ml_manager = MlManager::new(config);
    
    // Test generating recommendations from analytics data
    let analytics_data = serde_json::json!({
        "time_series": {
            "user_growth": [100, 120, 145, 168, 195, 230],
            "api_requests": [10000, 12500, 14200, 16800, 19500, 23000],
            "error_rates": [0.02, 0.018, 0.022, 0.015, 0.019, 0.017]
        },
        "seasonal_patterns": {
            "peak_hours": [9, 10, 11, 14, 15, 16],
            "low_usage_hours": [2, 3, 4, 5, 6]
        }
    });
    
    let recommendations = ml_manager.generate_recommendations(analytics_data).await;
    assert!(recommendations.is_ok());
    
    let recs = recommendations.unwrap();
    assert!(!recs.is_empty());
    
    // Should have capacity planning recommendations
    assert!(recs.iter().any(|r| r.to_lowercase().contains("capacity") || r.to_lowercase().contains("scaling")));
}

#[test]
fn test_ml_config_serialization() {
    // Test that ML configurations can be serialized/deserialized
    let config = MlConfig {
        model_type: ModelType::KMeansClustering,
        data_source: "redis://cache/analytics".to_string(),
        update_interval: 1800, // 30 minutes
        confidence_threshold: 0.85,
    };
    
    let json = serde_json::to_string(&config).unwrap();
    let deserialized: MlConfig = serde_json::from_str(&json).unwrap();
    
    assert_eq!(config.model_type, deserialized.model_type);
    assert_eq!(config.data_source, deserialized.data_source);
    assert_eq!(config.update_interval, deserialized.update_interval);
    assert_eq!(config.confidence_threshold, deserialized.confidence_threshold);
}