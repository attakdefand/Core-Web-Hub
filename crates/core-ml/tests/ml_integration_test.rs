//! Integration tests for the core-ml crate

use core_ml::{
    MlConfig, MlManager, ModelType, 
    UserBehaviorModel, PerformanceOptimizer
};
use ndarray::array;

#[tokio::test]
async fn test_ml_manager_full_workflow() {
    // Create ML configuration
    let config = MlConfig {
        model_type: ModelType::LinearRegression,
        data_source: "test_analytics_db".to_string(),
        update_interval: 300, // 5 minutes
        confidence_threshold: 0.85,
    };
    
    // Create ML manager
    let manager = MlManager::new(config);
    
    // Test training (mock)
    let training_data = array![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
    let train_result = manager.train_model(training_data).await;
    assert!(train_result.is_ok());
    
    // Test prediction
    let input_data = array![[10.0, 11.0]];
    let prediction_result = manager.predict(input_data).await;
    assert!(prediction_result.is_ok());
    
    let prediction = prediction_result.unwrap();
    assert!(prediction.confidence >= 0.85); // Should meet threshold
    assert_eq!(prediction.metadata["model"], "mock");
    
    // Test anomaly detection
    let anomaly_data = array![[1.0, 2.0], [100.0, 200.0]]; // Second point should be anomalous
    let anomaly_result = manager.detect_anomalies(anomaly_data).await;
    assert!(anomaly_result.is_ok());
    
    let anomalies = anomaly_result.unwrap();
    assert!(!anomalies.is_empty());
    assert!(anomalies[0].score > 0.9); // Should be highly anomalous
}

#[tokio::test]
async fn test_user_behavior_analysis() {
    let behavior_model = UserBehaviorModel::new();
    
    // Test behavior analysis
    let user_data = serde_json::json!({
        "user_id": "user_123",
        "session_count": 15,
        "avg_session_duration": 300,
        "actions": ["login", "view_profile", "update_settings", "logout"],
        "preferred_features": ["analytics", "reporting"]
    });
    
    let analysis_result = behavior_model.analyze_behavior(user_data).await;
    assert!(analysis_result.is_ok());
    
    let analysis = analysis_result.unwrap();
    assert!(analysis["clusters"].as_u64().is_some());
    assert!(analysis["patterns"].as_array().is_some());
    
    // Test user action prediction
    let predicted_actions = behavior_model.predict_user_actions("user_123").await;
    assert!(predicted_actions.is_ok());
    
    let actions = predicted_actions.unwrap();
    assert!(!actions.is_empty());
    assert!(actions.contains(&"view_profile".to_string()));
}

#[tokio::test]
async fn test_performance_optimization() {
    let optimizer = PerformanceOptimizer::new();
    
    // Test performance analysis
    let metrics = serde_json::json!({
        "timestamp": "2023-01-01T00:00:00Z",
        "cpu_usage": 85.5,
        "memory_usage_mb": 768,
        "disk_io_ops": 1200,
        "network_mbps": 45.2,
        "request_latency_ms": 150,
        "error_rate": 0.02
    });
    
    let recommendations = optimizer.analyze_performance(metrics).await;
    assert!(recommendations.is_ok());
    
    let recs = recommendations.unwrap();
    assert!(!recs.is_empty());
    assert!(recs.iter().any(|r| r.contains("worker")));
    
    // Test resource usage prediction
    let prediction = optimizer.predict_resource_usage(3600).await; // 1 hour
    assert!(prediction.is_ok());
    
    let pred = prediction.unwrap();
    assert!(pred["cpu_percent"].as_f64().is_some());
    assert!(pred["memory_mb"].as_u64().is_some());
}

#[tokio::test]
async fn test_different_model_types() {
    // Test linear regression model
    let lr_config = MlConfig {
        model_type: ModelType::LinearRegression,
        data_source: "test_data".to_string(),
        update_interval: 60,
        confidence_threshold: 0.8,
    };
    
    let lr_manager = MlManager::new(lr_config);
    let lr_input = array![[1.0, 2.0]];
    let lr_result = lr_manager.predict(lr_input).await;
    assert!(lr_result.is_ok());
    
    // Test decision tree model
    let dt_config = MlConfig {
        model_type: ModelType::DecisionTree,
        data_source: "test_data".to_string(),
        update_interval: 60,
        confidence_threshold: 0.8,
    };
    
    let dt_manager = MlManager::new(dt_config);
    let dt_input = array![[3.0, 4.0]];
    let dt_result = dt_manager.predict(dt_input).await;
    assert!(dt_result.is_ok());
    
    // Test clustering model
    let km_config = MlConfig {
        model_type: ModelType::KMeansClustering,
        data_source: "test_data".to_string(),
        update_interval: 60,
        confidence_threshold: 0.8,
    };
    
    let km_manager = MlManager::new(km_config);
    let km_input = array![[5.0, 6.0], [7.0, 8.0]];
    let km_result = km_manager.predict(km_input).await;
    assert!(km_result.is_ok());
}

#[tokio::test]
async fn test_anomaly_detection_workflow() {
    let config = MlConfig {
        model_type: ModelType::AnomalyDetection,
        data_source: "monitoring_data".to_string(),
        update_interval: 300,
        confidence_threshold: 0.9,
    };
    
    let manager = MlManager::new(config);
    
    // Normal data
    let normal_data = array![
        [1.0, 2.0, 3.0],
        [2.0, 3.0, 4.0],
        [1.5, 2.5, 3.5]
    ];
    
    let normal_anomalies = manager.detect_anomalies(normal_data).await.unwrap();
    // Should have few or no anomalies in normal data
    
    // Data with anomalies
    let anomalous_data = array![
        [1.0, 2.0, 3.0],
        [2.0, 3.0, 4.0],
        [100.0, 200.0, 300.0] // Clear anomaly
    ];
    
    let anomalies = manager.detect_anomalies(anomalous_data).await.unwrap();
    assert!(!anomalies.is_empty());
    
    // The anomalous point should have a high score
    let high_score_anomalies: Vec<_> = anomalies.iter()
        .filter(|a| a.score > 0.9)
        .collect();
    
    assert!(!high_score_anomalies.is_empty());
}