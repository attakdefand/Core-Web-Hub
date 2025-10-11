//! Load testing and optimization utilities

use std::time::{Duration, Instant};
use tokio::task;
use tracing::{info, warn};

/// Configuration for load testing
#[derive(Debug, Clone)]
pub struct LoadTestConfig {
    /// Number of concurrent users/clients
    pub concurrent_users: usize,
    /// Duration of the test
    pub duration: Duration,
    /// Requests per second per user
    pub requests_per_second: usize,
    /// Timeout for individual requests
    pub request_timeout: Duration,
}

impl Default for LoadTestConfig {
    fn default() -> Self {
        Self {
            concurrent_users: 10,
            duration: Duration::from_secs(30),
            requests_per_second: 10,
            request_timeout: Duration::from_secs(5),
        }
    }
}

/// Results from a load test
#[derive(Debug, Clone)]
pub struct LoadTestResult {
    /// Total requests made
    pub total_requests: usize,
    /// Successful requests
    pub successful_requests: usize,
    /// Failed requests
    pub failed_requests: usize,
    /// Average response time in milliseconds
    pub avg_response_time_ms: f64,
    /// 95th percentile response time in milliseconds
    pub p95_response_time_ms: f64,
    /// 99th percentile response time in milliseconds
    pub p99_response_time_ms: f64,
    /// Requests per second
    pub requests_per_second: f64,
    /// Error rate as percentage
    pub error_rate: f64,
}

/// Load testing runner
pub struct LoadTester {
    config: LoadTestConfig,
}

impl LoadTester {
    /// Create a new load tester with the given configuration
    pub fn new(config: LoadTestConfig) -> Self {
        Self { config }
    }

    /// Run a load test against the provided function
    pub async fn run_test<F, Fut>(&self, test_function: F) -> LoadTestResult
    where
        F: Fn() -> Fut + Clone + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<(), String>> + Send,
    {
        info!("Starting load test with {} concurrent users for {:?}",
              self.config.concurrent_users, self.config.duration);

        let start_time = Instant::now();
        let mut handles = Vec::new();
        let mut response_times = Vec::new();
        let mut total_requests = 0;
        let mut successful_requests = 0;
        let mut failed_requests = 0;

        // Spawn tasks for each concurrent user
        for _ in 0..self.config.concurrent_users {
            let user_function = test_function.clone();
            let request_timeout = self.config.request_timeout;
            let requests_per_second = self.config.requests_per_second;
            let test_duration = self.config.duration;

            let handle = task::spawn(async move {
                let mut user_response_times = Vec::new();
                let user_start = Instant::now();

                while user_start.elapsed() < test_duration {
                    // Send requests at the specified rate
                    let request_start = Instant::now();
                    
                    // Execute the test function with timeout
                    let result = tokio::time::timeout(
                        request_timeout,
                        user_function()
                    ).await;

                    match result {
                        Ok(Ok(_)) => {
                            successful_requests += 1;
                            user_response_times.push(request_start.elapsed().as_millis() as f64);
                        }
                        Ok(Err(e)) => {
                            failed_requests += 1;
                            warn!("Request failed: {}", e);
                        }
                        Err(_) => {
                            failed_requests += 1;
                            warn!("Request timed out");
                        }
                    }

                    total_requests += 1;

                    // Control request rate
                    let elapsed = request_start.elapsed();
                    let target_interval = Duration::from_micros(1_000_000 / requests_per_second as u64);
                    if elapsed < target_interval {
                        tokio::time::sleep(target_interval - elapsed).await;
                    }
                }

                (total_requests, successful_requests, failed_requests, user_response_times)
            });

            handles.push(handle);
        }

        // Wait for all tasks to complete
        for handle in handles {
            if let Ok((user_total, user_success, user_failed, user_times)) = handle.await {
                total_requests += user_total;
                successful_requests += user_success;
                failed_requests += user_failed;
                response_times.extend(user_times);
            }
        }

        // Calculate statistics
        response_times.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let avg_response_time_ms = if !response_times.is_empty() {
            response_times.iter().sum::<f64>() / response_times.len() as f64
        } else {
            0.0
        };

        let p95_response_time_ms = if !response_times.is_empty() {
            let index = (response_times.len() as f64 * 0.95) as usize;
            *response_times.get(index).unwrap_or(&0.0)
        } else {
            0.0
        };

        let p99_response_time_ms = if !response_times.is_empty() {
            let index = (response_times.len() as f64 * 0.99) as usize;
            *response_times.get(index).unwrap_or(&0.0)
        } else {
            0.0
        };

        let total_duration_secs = start_time.elapsed().as_secs_f64();
        let requests_per_second = total_requests as f64 / total_duration_secs;
        let error_rate = if total_requests > 0 {
            (failed_requests as f64 / total_requests as f64) * 100.0
        } else {
            0.0
        };

        LoadTestResult {
            total_requests,
            successful_requests,
            failed_requests,
            avg_response_time_ms,
            p95_response_time_ms,
            p99_response_time_ms,
            requests_per_second,
            error_rate,
        }
    }
}

/// Optimization recommendations based on load test results
#[derive(Debug, Clone)]
pub struct OptimizationRecommendations {
    pub increase_capacity: bool,
    pub optimize_database: bool,
    pub improve_caching: bool,
    pub adjust_timeouts: bool,
    pub reduce_payload_size: bool,
    pub implement_circuit_breaker: bool,
    pub add_rate_limiting: bool,
}

impl OptimizationRecommendations {
    /// Generate optimization recommendations based on load test results
    pub fn from_results(results: &LoadTestResult) -> Self {
        Self {
            increase_capacity: results.error_rate > 5.0 || results.avg_response_time_ms > 500.0,
            optimize_database: results.avg_response_time_ms > 200.0,
            improve_caching: results.avg_response_time_ms > 100.0,
            adjust_timeouts: results.error_rate > 10.0,
            reduce_payload_size: results.avg_response_time_ms > 300.0,
            implement_circuit_breaker: results.error_rate > 15.0,
            add_rate_limiting: results.requests_per_second > 1000.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    #[tokio::test]
    async fn test_load_tester_creation() {
        let config = LoadTestConfig::default();
        let tester = LoadTester::new(config);
        // This should not panic
    }

    #[tokio::test]
    async fn test_simple_load_test() {
        let config = LoadTestConfig {
            concurrent_users: 2,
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
                Ok(())
            }
        }).await;

        assert!(result.total_requests > 0);
        assert_eq!(result.failed_requests, 0);
        assert!(result.successful_requests > 0);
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
                if current_count % 3 == 0 {
                    Err("Simulated failure".to_string())
                } else {
                    Ok(())
                }
            }
        }).await;

        assert!(result.total_requests > 0);
        assert!(result.failed_requests > 0);
        assert!(result.successful_requests > 0);
        assert!(result.error_rate > 0.0);
    }

    #[test]
    fn test_optimization_recommendations() {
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

        let bad_results = LoadTestResult {
            total_requests: 1000,
            successful_requests: 800,
            failed_requests: 200,
            avg_response_time_ms: 800.0,
            p95_response_time_ms: 1500.0,
            p99_response_time_ms: 2000.0,
            requests_per_second: 1500.0,
            error_rate: 20.0,
        };

        let good_recommendations = OptimizationRecommendations::from_results(&good_results);
        let bad_recommendations = OptimizationRecommendations::from_results(&bad_results);

        // Good results should have fewer recommendations
        assert!(!good_recommendations.increase_capacity);
        assert!(!good_recommendations.implement_circuit_breaker);

        // Bad results should have more recommendations
        assert!(bad_recommendations.increase_capacity);
        assert!(bad_recommendations.implement_circuit_breaker);
    }
}