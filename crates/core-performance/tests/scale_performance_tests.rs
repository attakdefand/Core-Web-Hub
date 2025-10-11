//! Comprehensive tests for all Scale & Performance features

use core_performance::scaling::{
    HorizontalScaler, ScalingConfig, LoadBalancingStrategy, 
    ServiceInstance,
    MultiRegionManager, MultiRegionConfig, FailoverStrategy,
    PerformanceReporter, BenchmarkResult
};
use core_performance::load_testing::{LoadTester, LoadTestConfig, OptimizationRecommendations};
use core_resilience::circuit_breaker::{CircuitBreaker, CircuitState};
use core_resilience::retry;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[test]
fn test_horizontal_scaling_with_load_balancing() {
    // Test horizontal scaling capabilities with different load balancing strategies
    let strategies = vec![
        LoadBalancingStrategy::RoundRobin,
        LoadBalancingStrategy::LeastConnections,
        LoadBalancingStrategy::Random,
    ];

    for strategy in strategies {
        let mut scaler = HorizontalScaler::new(ScalingConfig {
            load_balancing_strategy: strategy.clone(),
            ..Default::default()
        });

        // Add multiple instances
        for i in 1..=5 {
            let instance = ServiceInstance::new(
                format!("instance-{}", i),
                "127.0.0.1".to_string(),
                (8080 + i) as u16
            );
            scaler.add_instance(instance);
        }

        assert_eq!(scaler.instance_count(), 5);
        assert_eq!(scaler.healthy_instance_count(), 5);

        // Test instance selection
        let mut selected_instances = Vec::new();
        for _ in 0..10 {
            if let Some(instance) = scaler.select_instance() {
                selected_instances.push(instance.id.clone());
            }
        }

        assert!(!selected_instances.is_empty());
        
        // Verify that instances are being selected (strategy-specific validation would be more detailed)
        assert!(selected_instances.iter().all(|id| id.starts_with("instance-")));
    }
}

#[test]
fn test_multi_region_deployment() {
    // Test multi-region deployment with different failover strategies
    let strategies = vec![
        FailoverStrategy::Failover,
        FailoverStrategy::ActiveActive,
        FailoverStrategy::GeoRouting,
    ];

    for strategy in strategies {
        let mut manager = MultiRegionManager::new(MultiRegionConfig {
            regions: vec!["us-east-1".to_string(), "eu-west-1".to_string(), "ap-south-1".to_string()],
            primary_region: "us-east-1".to_string(),
            failover_strategy: strategy.clone(),
            ..Default::default()
        });

        // Add instances to different regions
        for region in &["us-east-1", "eu-west-1", "ap-south-1"] {
            let instance = ServiceInstance::new(
                format!("{}-instance-1", region),
                "127.0.0.1".to_string(),
                8080
            );
            assert!(manager.add_instance_to_region(region, instance));
        }

        // Test instance selection across regions
        let selected = manager.select_instance_across_regions();
        assert!(selected.is_some());
        
        let (region, instance) = selected.unwrap();
        assert!(["us-east-1", "eu-west-1", "ap-south-1"].contains(&region.as_str()));
        assert!(instance.id.starts_with(&format!("{}-", region)));
    }
}

#[test]
fn test_performance_benchmarking_and_reporting() {
    let mut reporter = PerformanceReporter::new();

    // Add various benchmark results
    let benchmarks = vec![
        BenchmarkResult {
            test_name: "http_get_request".to_string(),
            duration_ms: 1000.0,
            throughput_rps: 1000.0,
            latency_p50_ms: 5.0,
            latency_p95_ms: 15.0,
            latency_p99_ms: 25.0,
            error_rate: 0.1,
            memory_usage_mb: 50.0,
            cpu_usage_percent: 25.0,
        },
        BenchmarkResult {
            test_name: "database_query".to_string(),
            duration_ms: 2000.0,
            throughput_rps: 500.0,
            latency_p50_ms: 10.0,
            latency_p95_ms: 30.0,
            latency_p99_ms: 50.0,
            error_rate: 0.5,
            memory_usage_mb: 75.0,
            cpu_usage_percent: 40.0,
        },
        BenchmarkResult {
            test_name: "cache_lookup".to_string(),
            duration_ms: 500.0,
            throughput_rps: 2000.0,
            latency_p50_ms: 1.0,
            latency_p95_ms: 3.0,
            latency_p99_ms: 5.0,
            error_rate: 0.0,
            memory_usage_mb: 25.0,
            cpu_usage_percent: 10.0,
        },
    ];

    for benchmark in benchmarks {
        reporter.add_result(benchmark);
    }

    // We can't directly access the private results field, but we can check the summary
    let summary = reporter.generate_summary();
    assert_eq!(summary["total_tests"], 3);

    // Test summary generation
    let summary = reporter.generate_summary();
    assert_eq!(summary["total_tests"], 3);
    assert!(summary["average_throughput_rps"].as_f64().unwrap() > 0.0);
    assert!(summary["average_latency_p50_ms"].as_f64().unwrap() > 0.0);

    // Test HTML report generation
    let html_report = reporter.generate_html_report();
    assert!(html_report.contains("<title>Performance Benchmark Report</title>"));
    assert!(html_report.contains("http_get_request"));
    assert!(html_report.contains("database_query"));
    assert!(html_report.contains("cache_lookup"));
}

#[tokio::test]
async fn test_load_testing_integration() {
    // Test the load testing functionality
    let config = LoadTestConfig {
        concurrent_users: 5,
        duration: Duration::from_secs(2),
        requests_per_second: 10,
        ..Default::default()
    };

    let tester = LoadTester::new(config);
    let call_count = Arc::new(AtomicU32::new(0));

    let result = tester.run_test(move || {
        let count = Arc::clone(&call_count);
        async move {
            count.fetch_add(1, Ordering::SeqCst);
            // Simulate some work
            tokio::time::sleep(Duration::from_millis(5)).await;
            Ok(())
        }
    }).await;

    assert!(result.total_requests > 0);
    assert_eq!(result.failed_requests, 0);
    assert!(result.requests_per_second > 0.0);

    // Generate optimization recommendations based on results
    let recommendations = OptimizationRecommendations::from_results(&result);
    // With these parameters, we shouldn't need major optimizations
    assert!(!recommendations.implement_circuit_breaker);
}

#[test]
fn test_advanced_resilience_patterns() {
    // Test circuit breaker functionality
    let cb = CircuitBreaker::new(3, Duration::from_millis(100));
    
    assert_eq!(cb.get_state(), CircuitState::Closed);
    assert!(cb.can_execute());

    // Cause failures to trip the circuit breaker
    cb.on_failure();
    cb.on_failure();
    assert_eq!(cb.get_state(), CircuitState::Closed); // Not yet tripped
    
    cb.on_failure();
    assert_eq!(cb.get_state(), CircuitState::Open); // Now tripped
    assert!(!cb.can_execute()); // Should not allow execution

    // Test retry functionality
    let mut attempts = 0;
    let result = retry::retry(|| -> Result<String, &'static str> {
        attempts += 1;
        if attempts < 3 {
            Err("temporary failure")
        } else {
            Ok("success".to_string())
        }
    }, 3, 100);
    
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "success");
    assert_eq!(attempts, 3);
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
    scaler.add_instance(instance);

    // Test scaling decisions (these are simplified since we can't directly modify metrics)
    assert!(!scaler.should_scale_up()); // Should not scale up with normal usage
    assert!(!scaler.should_scale_down()); // Should not scale down with normal usage
    
    // Test instance count methods
    assert_eq!(scaler.instance_count(), 1);
    assert_eq!(scaler.healthy_instance_count(), 1);
}

#[tokio::test]
async fn test_complete_performance_workflow() {
    // This test demonstrates a complete workflow combining all Scale & Performance features
    
    // 1. Set up horizontal scaling with multiple instances
    let mut scaler = HorizontalScaler::new(ScalingConfig {
        load_balancing_strategy: LoadBalancingStrategy::RoundRobin,
        ..Default::default()
    });

    for i in 1..=3 {
        let instance = ServiceInstance::new(
            format!("web-{}", i),
            "127.0.0.1".to_string(),
            (8080 + i) as u16
        );
        scaler.add_instance(instance);
    }

    // 2. Set up multi-region deployment
    let mut region_manager = MultiRegionManager::new(MultiRegionConfig {
        regions: vec!["us-east-1".to_string(), "eu-west-1".to_string()],
        primary_region: "us-east-1".to_string(),
        failover_strategy: FailoverStrategy::ActiveActive,
        ..Default::default()
    });

    // Add instances to regions
    for region in &["us-east-1", "eu-west-1"] {
        for i in 1..=2 {
            let instance = ServiceInstance::new(
                format!("{}-web-{}", region, i),
                "127.0.0.1".to_string(),
                (8080 + i) as u16
            );
            region_manager.add_instance_to_region(region, instance);
        }
    }

    // 3. Run load test
    let load_config = LoadTestConfig {
        concurrent_users: 3,
        duration: Duration::from_secs(1),
        requests_per_second: 5,
        ..Default::default()
    };

    let tester = LoadTester::new(load_config);
    let result = tester.run_test(|| async {
        // Simulate selecting an instance from the scaler
        // In a real application, this would be an actual HTTP request
        Ok(())
    }).await;

    // 4. Generate performance report
    let mut reporter = PerformanceReporter::new();
    let benchmark_result = BenchmarkResult {
        test_name: "complete_workflow_test".to_string(),
        duration_ms: 1000.0,
        throughput_rps: result.requests_per_second,
        latency_p50_ms: result.avg_response_time_ms,
        latency_p95_ms: result.p95_response_time_ms,
        latency_p99_ms: result.p99_response_time_ms,
        error_rate: result.error_rate,
        memory_usage_mb: 0.0, // Not measured in this test
        cpu_usage_percent: 0.0, // Not measured in this test
    };
    reporter.add_result(benchmark_result);

    // 5. Generate optimization recommendations
    let _recommendations = OptimizationRecommendations::from_results(&result);

    // Verify all components worked together
    assert_eq!(scaler.instance_count(), 3);
    assert_eq!(scaler.healthy_instance_count(), 3);
    assert!(region_manager.get_region_scaler("us-east-1").is_some());
    assert!(region_manager.get_region_scaler("eu-west-1").is_some());
    assert!(result.total_requests > 0);
    // We can't directly access the private results field, but we can check the summary
    let summary = reporter.generate_summary();
    assert!(summary["total_tests"].as_i64().unwrap() > 0);
    
    // The test should complete successfully
    assert!(true);
}