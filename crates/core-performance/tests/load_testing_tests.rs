//! Tests for load testing functionality

use core_performance::load_testing::{LoadTester, LoadTestConfig, LoadTestResult, OptimizationRecommendations};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[tokio::test]
async fn test_load_tester_creation() {
    let config = LoadTestConfig::default();
    let tester = LoadTester::new(config);
    
    // This test just verifies that the LoadTester can be created without panicking
    // The actual implementation is tested in other tests
}

#[tokio::test]
async fn test_successful_load_test() {
    let config = LoadTestConfig {
        concurrent_users: 3,
        duration: Duration::from_secs(2),
        requests_per_second: 5,
        ..Default::default()
    };

    let tester = LoadTester::new(config);
    let call_count = Arc::new(AtomicU32::new(0));

    let result = tester.run_test(move || {
        let count = Arc::clone(&call_count);
        async move {
            count.fetch_add(1, Ordering::SeqCst);
            // Simulate some work
            tokio::time::sleep(Duration::from_millis(10)).await;
            Ok(())
        }
    }).await;

    // Verify that we got some requests
    assert!(result.total_requests > 0);
    assert_eq!(result.failed_requests, 0);
    assert_eq!(result.successful_requests, result.total_requests);
    assert!(result.avg_response_time_ms > 0.0);
    assert!(result.requests_per_second > 0.0);
    assert_eq!(result.error_rate, 0.0);
}

#[tokio::test]
async fn test_load_test_with_failures() {
    let config = LoadTestConfig {
        concurrent_users: 2,
        duration: Duration::from_secs(1),
        requests_per_second: 10,
        ..Default::default()
    };

    let tester = LoadTester::new(config);
    let call_count = Arc::new(AtomicU32::new(0));

    let result = tester.run_test(move || {
        let count = Arc::clone(&call_count);
        async move {
            let current_count = count.fetch_add(1, Ordering::SeqCst);
            // Fail every 3rd request
            if current_count % 3 == 0 {
                Err("Simulated failure".to_string())
            } else {
                Ok(())
            }
        }
    }).await;

    // Verify that we got some requests and some failures
    assert!(result.total_requests > 0);
    assert!(result.failed_requests > 0);
    assert!(result.successful_requests > 0);
    assert_eq!(result.successful_requests + result.failed_requests, result.total_requests);
    assert!(result.error_rate > 0.0);
}

#[tokio::test]
async fn test_load_test_with_timeouts() {
    let config = LoadTestConfig {
        concurrent_users: 2,
        duration: Duration::from_secs(1),
        requests_per_second: 5,
        request_timeout: Duration::from_millis(50),
        ..Default::default()
    };

    let tester = LoadTester::new(config);

    let result = tester.run_test(|| async {
        // Simulate a slow operation that exceeds the timeout
        tokio::time::sleep(Duration::from_millis(100)).await;
        Ok(())
    }).await;

    // All requests should time out and be counted as failures
    assert!(result.total_requests > 0);
    assert_eq!(result.failed_requests, result.total_requests);
    assert_eq!(result.successful_requests, 0);
    assert_eq!(result.error_rate, 100.0);
}

#[tokio::test]
async fn test_high_concurrency_load_test() {
    let config = LoadTestConfig {
        concurrent_users: 10,
        duration: Duration::from_secs(1),
        requests_per_second: 20,
        ..Default::default()
    };

    let tester = LoadTester::new(config);

    let result = tester.run_test(|| async {
        // Simulate a quick successful operation
        Ok(())
    }).await;

    // Should have executed a reasonable number of requests
    assert!(result.total_requests > 50); // Expect at least 50 requests with 10 users * 20 RPS * 1 sec
    assert_eq!(result.failed_requests, 0);
    assert_eq!(result.successful_requests, result.total_requests);
}

#[test]
fn test_load_test_config_default() {
    let config = LoadTestConfig::default();
    assert_eq!(config.concurrent_users, 10);
    assert_eq!(config.duration, Duration::from_secs(30));
    assert_eq!(config.requests_per_second, 10);
    assert_eq!(config.request_timeout, Duration::from_secs(5));
}

#[test]
fn test_load_test_result_creation() {
    let result = LoadTestResult {
        total_requests: 1000,
        successful_requests: 950,
        failed_requests: 50,
        avg_response_time_ms: 150.5,
        p95_response_time_ms: 300.0,
        p99_response_time_ms: 500.0,
        requests_per_second: 100.5,
        error_rate: 5.0,
    };

    assert_eq!(result.total_requests, 1000);
    assert_eq!(result.successful_requests, 950);
    assert_eq!(result.failed_requests, 50);
    assert_eq!(result.avg_response_time_ms, 150.5);
    assert_eq!(result.error_rate, 5.0);
}

#[test]
fn test_optimization_recommendations_from_good_results() {
    let good_results = LoadTestResult {
        total_requests: 1000,
        successful_requests: 990,
        failed_requests: 10,
        avg_response_time_ms: 50.0,
        p95_response_time_ms: 100.0,
        p99_response_time_ms: 150.0,
        requests_per_second: 100.0,
        error_rate: 1.0,
    };

    let recommendations = OptimizationRecommendations::from_results(&good_results);
    
    // Good results should not recommend major changes
    assert!(!recommendations.increase_capacity);
    assert!(!recommendations.optimize_database);
    assert!(!recommendations.implement_circuit_breaker);
    assert!(!recommendations.adjust_timeouts);
}

#[test]
fn test_optimization_recommendations_from_poor_results() {
    let poor_results = LoadTestResult {
        total_requests: 1000,
        successful_requests: 800,
        failed_requests: 200,
        avg_response_time_ms: 800.0,
        p95_response_time_ms: 1500.0,
        p99_response_time_ms: 2000.0,
        requests_per_second: 1500.0,
        error_rate: 20.0,
    };

    let recommendations = OptimizationRecommendations::from_results(&poor_results);
    
    // Poor results should recommend improvements
    assert!(recommendations.increase_capacity);
    assert!(recommendations.optimize_database);
    assert!(recommendations.implement_circuit_breaker);
    assert!(recommendations.adjust_timeouts);
    assert!(recommendations.add_rate_limiting);
}

#[test]
fn test_optimization_recommendations_from_moderate_results() {
    let moderate_results = LoadTestResult {
        total_requests: 1000,
        successful_requests: 900,
        failed_requests: 100,
        avg_response_time_ms: 300.0,
        p95_response_time_ms: 600.0,
        p99_response_time_ms: 900.0,
        requests_per_second: 500.0,
        error_rate: 10.1, // Slightly above 10.0 to trigger adjust_timeouts recommendation
    };

    let recommendations = OptimizationRecommendations::from_results(&moderate_results);
    
    // Moderate results should recommend some improvements
    assert!(recommendations.increase_capacity);
    assert!(recommendations.optimize_database);
    assert!(recommendations.improve_caching);
    assert!(recommendations.adjust_timeouts);
}