//! Tests for horizontal scaling and multi-region deployment functionality

use core_performance::scaling::{
    HorizontalScaler, ScalingConfig, LoadBalancingStrategy, 
    ServiceInstance,
    MultiRegionManager, MultiRegionConfig, FailoverStrategy,
    PerformanceReporter, BenchmarkResult
};

#[test]
fn test_horizontal_scaler_creation() {
    let config = ScalingConfig::default();
    let scaler = HorizontalScaler::new(config);
    
    assert_eq!(scaler.instance_count(), 0);
    assert_eq!(scaler.healthy_instance_count(), 0);
    assert!(scaler.select_instance().is_none());
}

#[test]
fn test_add_and_remove_instances() {
    let mut scaler = HorizontalScaler::new(ScalingConfig::default());
    
    // Add instances
    let instance1 = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
    let instance2 = ServiceInstance::new("instance-2".to_string(), "127.0.0.1".to_string(), 8081);
    
    scaler.add_instance(instance1);
    scaler.add_instance(instance2);
    
    assert_eq!(scaler.instance_count(), 2);
    assert_eq!(scaler.healthy_instance_count(), 2);
    
    // Remove one instance
    assert!(scaler.remove_instance("instance-1"));
    assert_eq!(scaler.instance_count(), 1);
    
    // Try to remove non-existent instance
    assert!(!scaler.remove_instance("non-existent"));
    assert_eq!(scaler.instance_count(), 1);
}

#[test]
fn test_instance_connection_tracking() {
    let instance = ServiceInstance::new("test-instance".to_string(), "127.0.0.1".to_string(), 8080);
    
    assert_eq!(instance.get_connection_count(), 0);
    
    let count1 = instance.increment_connections();
    assert_eq!(count1, 1);
    assert_eq!(instance.get_connection_count(), 1);
    
    let count2 = instance.increment_connections();
    assert_eq!(count2, 2);
    assert_eq!(instance.get_connection_count(), 2);
    
    let count3 = instance.decrement_connections();
    assert_eq!(count3, 1);
    assert_eq!(instance.get_connection_count(), 1);
}

#[test]
fn test_round_robin_load_balancing() {
    let mut scaler = HorizontalScaler::new(ScalingConfig {
        load_balancing_strategy: LoadBalancingStrategy::RoundRobin,
        ..Default::default()
    });
    
    let instance1 = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
    let instance2 = ServiceInstance::new("instance-2".to_string(), "127.0.0.1".to_string(), 8081);
    let instance3 = ServiceInstance::new("instance-3".to_string(), "127.0.0.1".to_string(), 8082);
    
    scaler.add_instance(instance1);
    scaler.add_instance(instance2);
    scaler.add_instance(instance3);
    
    // Test round-robin selection
    let selected1 = scaler.select_instance();
    let selected2 = scaler.select_instance();
    let selected3 = scaler.select_instance();
    let selected4 = scaler.select_instance(); // Should wrap around
    
    assert!(selected1.is_some());
    assert!(selected2.is_some());
    assert!(selected3.is_some());
    assert!(selected4.is_some());
    
    // Check that selection rotates through instances
    let id1 = selected1.unwrap().id.clone();
    let id2 = selected2.unwrap().id.clone();
    let id3 = selected3.unwrap().id.clone();
    let id4 = selected4.unwrap().id.clone();
    
    assert_ne!(id1, id2);
    assert_ne!(id2, id3);
    assert_eq!(id1, id4); // Should wrap around
}

#[test]
fn test_least_connections_load_balancing() {
    let mut scaler = HorizontalScaler::new(ScalingConfig {
        load_balancing_strategy: LoadBalancingStrategy::LeastConnections,
        ..Default::default()
    });
    
    let instance1 = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
    let instance2 = ServiceInstance::new("instance-2".to_string(), "127.0.0.1".to_string(), 8081);
    
    scaler.add_instance(instance1);
    scaler.add_instance(instance2);
    
    // Get instances directly to manipulate connection counts
    let inst1 = scaler.get_instance("instance-1").unwrap();
    let _inst2 = scaler.get_instance("instance-2").unwrap();
    
    // Add connections to instance-1
    inst1.increment_connections();
    inst1.increment_connections();
    
    // instance-2 should be selected as it has fewer connections
    let selected = scaler.select_instance();
    assert!(selected.is_some());
    assert_eq!(selected.unwrap().id, "instance-2");
}

#[test]
fn test_random_load_balancing() {
    let mut scaler = HorizontalScaler::new(ScalingConfig {
        load_balancing_strategy: LoadBalancingStrategy::Random,
        ..Default::default()
    });
    
    let instance1 = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
    scaler.add_instance(instance1);
    
    // With only one instance, random should always select it
    for _ in 0..10 {
        let selected = scaler.select_instance();
        assert!(selected.is_some());
        assert_eq!(selected.unwrap().id, "instance-1");
    }
}

#[test]
fn test_scaling_decisions() {
    let mut scaler = HorizontalScaler::new(ScalingConfig {
        auto_scaling_threshold: 75.0,
        max_instances: 5,
        min_instances: 1,
        ..Default::default()
    });
    
    let instance = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
    // Note: We can't directly modify cpu_usage in tests due to the way the struct is designed
    // In a real implementation, we would have methods to update these values
    
    scaler.add_instance(instance);
    
    // Test with mock conditions
    assert!(!scaler.should_scale_up()); // Should not scale up with normal usage
    assert!(!scaler.should_scale_down()); // Should not scale down with normal usage
}

#[test]
fn test_multi_region_manager_creation() {
    let config = MultiRegionConfig::default();
    let manager = MultiRegionManager::new(config);
    
    // Should have scalers for default regions
    assert!(manager.get_region_scaler("us-east-1").is_some());
    assert!(manager.get_region_scaler("eu-west-1").is_some());
    assert!(manager.get_region_scaler("non-existent").is_none());
}

#[test]
fn test_multi_region_instance_management() {
    let mut manager = MultiRegionManager::new(MultiRegionConfig::default());
    
    let instance = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
    assert!(manager.add_instance_to_region("us-east-1", instance));
    
    let scaler = manager.get_region_scaler("us-east-1").unwrap();
    assert_eq!(scaler.instance_count(), 1);
    
    // Try to add to non-existent region
    let instance2 = ServiceInstance::new("instance-2".to_string(), "127.0.0.1".to_string(), 8081);
    assert!(!manager.add_instance_to_region("non-existent-region", instance2));
}

#[test]
fn test_failover_strategy() {
    let mut manager = MultiRegionManager::new(MultiRegionConfig {
        failover_strategy: FailoverStrategy::Failover,
        primary_region: "us-east-1".to_string(),
        ..Default::default()
    });
    
    // Add instances to primary region
    let instance1 = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
    manager.add_instance_to_region("us-east-1", instance1);
    
    // Should select from primary region
    let selected = manager.select_instance_across_regions();
    assert!(selected.is_some());
    assert_eq!(selected.unwrap().0, "us-east-1");
}

#[test]
fn test_active_active_strategy() {
    let mut manager = MultiRegionManager::new(MultiRegionConfig {
        failover_strategy: FailoverStrategy::ActiveActive,
        ..Default::default()
    });
    
    // Add instances to both regions
    let instance1 = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
    let instance2 = ServiceInstance::new("instance-2".to_string(), "127.0.0.1".to_string(), 8081);
    
    manager.add_instance_to_region("us-east-1", instance1);
    manager.add_instance_to_region("eu-west-1", instance2);
    
    // Should be able to select from either region
    let selected = manager.select_instance_across_regions();
    assert!(selected.is_some());
}

#[test]
fn test_performance_reporter() {
    let mut reporter = PerformanceReporter::new();
    
    // Test with no results
    let summary = reporter.generate_summary();
    assert_eq!(summary["message"], "No benchmark results available");
    
    // Add a benchmark result
    let result = BenchmarkResult {
        test_name: "http_get_request".to_string(),
        duration_ms: 1000.0,
        throughput_rps: 1000.0,
        latency_p50_ms: 5.0,
        latency_p95_ms: 15.0,
        latency_p99_ms: 25.0,
        error_rate: 0.1,
        memory_usage_mb: 50.0,
        cpu_usage_percent: 25.0,
    };
    
    reporter.add_result(result);
    // We can't directly access the private results field, but we can check the summary
    let summary = reporter.generate_summary();
    assert_eq!(summary["total_tests"], 1);
    
    // Test summary generation
    let summary = reporter.generate_summary();
    assert_eq!(summary["total_tests"], 1);
    assert!(summary["average_throughput_rps"].as_f64().unwrap() > 0.0);
    
    // Test HTML report generation
    let html_report = reporter.generate_html_report();
    assert!(html_report.contains("<title>Performance Benchmark Report</title>"));
    assert!(html_report.contains("http_get_request"));
}

#[test]
fn test_benchmark_result_creation() {
    let result = BenchmarkResult {
        test_name: "database_query".to_string(),
        duration_ms: 500.0,
        throughput_rps: 2000.0,
        latency_p50_ms: 2.0,
        latency_p95_ms: 8.0,
        latency_p99_ms: 15.0,
        error_rate: 0.05,
        memory_usage_mb: 75.0,
        cpu_usage_percent: 30.0,
    };
    
    assert_eq!(result.test_name, "database_query");
    assert_eq!(result.throughput_rps, 2000.0);
    assert_eq!(result.error_rate, 0.05);
}