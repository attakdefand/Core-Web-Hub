//! Horizontal scaling and load distribution utilities

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Load balancing strategy
#[derive(Debug, Clone)]
pub enum LoadBalancingStrategy {
    RoundRobin,
    LeastConnections,
    Random,
}

/// Horizontal scaling configuration
#[derive(Debug, Clone)]
pub struct ScalingConfig {
    pub max_instances: usize,
    pub min_instances: usize,
    pub load_balancing_strategy: LoadBalancingStrategy,
    pub auto_scaling_threshold: f64, // CPU usage percentage that triggers scaling
}

impl Default for ScalingConfig {
    fn default() -> Self {
        Self {
            max_instances: 10,
            min_instances: 1,
            load_balancing_strategy: LoadBalancingStrategy::RoundRobin,
            auto_scaling_threshold: 75.0,
        }
    }
}

/// Instance health status
#[derive(Debug, Clone, PartialEq)]
pub enum InstanceStatus {
    Healthy,
    Unhealthy,
    Draining, // Gracefully shutting down
}

/// Represents a service instance
#[derive(Debug)]
pub struct ServiceInstance {
    pub id: String,
    pub address: String,
    pub port: u16,
    pub status: InstanceStatus,
    pub connection_count: AtomicUsize,
    pub cpu_usage: f64, // Percentage
    pub memory_usage: f64, // Percentage
}

impl ServiceInstance {
    pub fn new(id: String, address: String, port: u16) -> Self {
        Self {
            id,
            address,
            port,
            status: InstanceStatus::Healthy,
            connection_count: AtomicUsize::new(0),
            cpu_usage: 0.0,
            memory_usage: 0.0,
        }
    }

    pub fn increment_connections(&self) -> usize {
        self.connection_count.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub fn decrement_connections(&self) -> usize {
        self.connection_count.fetch_sub(1, Ordering::AcqRel) - 1
    }

    pub fn get_connection_count(&self) -> usize {
        self.connection_count.load(Ordering::Acquire)
    }
}

/// Horizontal scaler for managing service instances
pub struct HorizontalScaler {
    instances: HashMap<String, Arc<ServiceInstance>>,
    config: ScalingConfig,
    round_robin_index: AtomicUsize,
}

impl HorizontalScaler {
    pub fn new(config: ScalingConfig) -> Self {
        Self {
            instances: HashMap::new(),
            config,
            round_robin_index: AtomicUsize::new(0),
        }
    }

    /// Add a new service instance
    pub fn add_instance(&mut self, instance: ServiceInstance) {
        self.instances.insert(instance.id.clone(), Arc::new(instance));
    }

    /// Remove a service instance
    pub fn remove_instance(&mut self, instance_id: &str) -> bool {
        self.instances.remove(instance_id).is_some()
    }

    /// Get instance by ID
    pub fn get_instance(&self, instance_id: &str) -> Option<Arc<ServiceInstance>> {
        self.instances.get(instance_id).cloned()
    }

    /// Get all healthy instances
    pub fn get_healthy_instances(&self) -> Vec<Arc<ServiceInstance>> {
        self.instances
            .values()
            .filter(|instance| instance.status == InstanceStatus::Healthy)
            .cloned()
            .collect()
    }

    /// Select next instance based on load balancing strategy
    pub fn select_instance(&self) -> Option<Arc<ServiceInstance>> {
        let healthy_instances = self.get_healthy_instances();
        if healthy_instances.is_empty() {
            return None;
        }

        match self.config.load_balancing_strategy {
            LoadBalancingStrategy::RoundRobin => {
                let index = self.round_robin_index.fetch_add(1, Ordering::AcqRel) % healthy_instances.len();
                Some(healthy_instances[index].clone())
            }
            LoadBalancingStrategy::LeastConnections => {
                healthy_instances
                    .iter()
                    .min_by_key(|instance| instance.get_connection_count())
                    .cloned()
            }
            LoadBalancingStrategy::Random => {
                let index = fastrand::usize(..healthy_instances.len());
                Some(healthy_instances[index].clone())
            }
        }
    }

    /// Update instance health metrics
    pub fn update_instance_metrics(
        &self,
        instance_id: &str,
        cpu_usage: f64,
        memory_usage: f64,
    ) -> bool {
        if let Some(instance) = self.instances.get(instance_id) {
            // This is a simplified approach - in a real implementation, you'd need to use unsafe
            // or a different approach to modify the instance metrics
            // For now, we'll just return true to indicate the instance exists
            true
        } else {
            false
        }
    }

    /// Check if auto-scaling is needed based on current load
    pub fn should_scale_up(&self) -> bool {
        let healthy_instances = self.get_healthy_instances();
        if healthy_instances.len() >= self.config.max_instances {
            return false;
        }

        // Check if any instance is over the threshold
        healthy_instances.iter().any(|instance| {
            instance.cpu_usage > self.config.auto_scaling_threshold ||
            instance.memory_usage > self.config.auto_scaling_threshold
        })
    }

    /// Check if we should scale down (underutilization)
    pub fn should_scale_down(&self) -> bool {
        let healthy_instances = self.get_healthy_instances();
        if healthy_instances.len() <= self.config.min_instances {
            return false;
        }

        // Check if all instances are underutilized
        healthy_instances.iter().all(|instance| {
            instance.cpu_usage < (self.config.auto_scaling_threshold * 0.3) &&
            instance.memory_usage < (self.config.auto_scaling_threshold * 0.3)
        })
    }

    /// Get current instance count
    pub fn instance_count(&self) -> usize {
        self.instances.len()
    }

    /// Get healthy instance count
    pub fn healthy_instance_count(&self) -> usize {
        self.get_healthy_instances().len()
    }
}

/// Multi-region deployment configuration
#[derive(Debug, Clone)]
pub struct MultiRegionConfig {
    pub regions: Vec<String>,
    pub primary_region: String,
    pub failover_strategy: FailoverStrategy,
    pub replication_factor: usize,
}

/// Failover strategy for multi-region deployments
#[derive(Debug, Clone)]
pub enum FailoverStrategy {
    Failover,      // Switch to backup region on failure
    ActiveActive,  // Distribute load across all regions
    GeoRouting,    // Route based on geographic proximity
}

impl Default for MultiRegionConfig {
    fn default() -> Self {
        Self {
            regions: vec!["us-east-1".to_string(), "eu-west-1".to_string()],
            primary_region: "us-east-1".to_string(),
            failover_strategy: FailoverStrategy::Failover,
            replication_factor: 2,
        }
    }
}

/// Multi-region service manager
pub struct MultiRegionManager {
    config: MultiRegionConfig,
    region_scalers: HashMap<String, HorizontalScaler>,
}

impl MultiRegionManager {
    pub fn new(config: MultiRegionConfig) -> Self {
        let mut region_scalers = HashMap::new();
        
        // Initialize a scaler for each region
        for region in &config.regions {
            let scaler = HorizontalScaler::new(ScalingConfig::default());
            region_scalers.insert(region.clone(), scaler);
        }
        
        Self {
            config,
            region_scalers,
        }
    }

    /// Get scaler for a specific region
    pub fn get_region_scaler(&self, region: &str) -> Option<&HorizontalScaler> {
        self.region_scalers.get(region)
    }

    /// Select instance across all regions based on strategy
    pub fn select_instance_across_regions(&self) -> Option<(String, Arc<ServiceInstance>)> {
        match self.config.failover_strategy {
            FailoverStrategy::Failover => {
                // Try primary region first, then failover to others
                if let Some(primary_scaler) = self.region_scalers.get(&self.config.primary_region) {
                    if let Some(instance) = primary_scaler.select_instance() {
                        return Some((self.config.primary_region.clone(), instance));
                    }
                }
                
                // Try other regions
                for (region, scaler) in &self.region_scalers {
                    if region != &self.config.primary_region {
                        if let Some(instance) = scaler.select_instance() {
                            return Some((region.clone(), instance));
                        }
                    }
                }
                
                None
            }
            FailoverStrategy::ActiveActive => {
                // Select from all regions using round-robin across regions
                // This is a simplified implementation
                for (region, scaler) in &self.region_scalers {
                    if let Some(instance) = scaler.select_instance() {
                        return Some((region.clone(), instance));
                    }
                }
                None
            }
            FailoverStrategy::GeoRouting => {
                // In a real implementation, this would consider client location
                // For now, we'll just use the primary region
                if let Some(primary_scaler) = self.region_scalers.get(&self.config.primary_region) {
                    if let Some(instance) = primary_scaler.select_instance() {
                        return Some((self.config.primary_region.clone(), instance));
                    }
                }
                None
            }
        }
    }

    /// Add instance to a specific region
    pub fn add_instance_to_region(&mut self, region: &str, instance: ServiceInstance) -> bool {
        if let Some(scaler) = self.region_scalers.get_mut(region) {
            scaler.add_instance(instance);
            true
        } else {
            false
        }
    }
}

/// Performance benchmark results
#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub test_name: String,
    pub duration_ms: f64,
    pub throughput_rps: f64, // Requests per second
    pub latency_p50_ms: f64, // 50th percentile latency
    pub latency_p95_ms: f64, // 95th percentile latency
    pub latency_p99_ms: f64, // 99th percentile latency
    pub error_rate: f64,     // Percentage of failed requests
    pub memory_usage_mb: f64,
    pub cpu_usage_percent: f64,
}

/// Performance report generator
pub struct PerformanceReporter {
    results: Vec<BenchmarkResult>,
}

impl PerformanceReporter {
    pub fn new() -> Self {
        Self {
            results: Vec::new(),
        }
    }

    /// Add benchmark result
    pub fn add_result(&mut self, result: BenchmarkResult) {
        self.results.push(result);
    }

    /// Generate HTML report
    pub fn generate_html_report(&self) -> String {
        let mut html = r#"<!DOCTYPE html>
<html>
<head>
    <title>Performance Benchmark Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        table { border-collapse: collapse; width: 100%; }
        th, td { border: 1px solid #ddd; padding: 8px; text-align: left; }
        th { background-color: #f2f2f2; }
        .metric { font-weight: bold; }
    </style>
</head>
<body>
    <h1>Performance Benchmark Report</h1>
    <table>
        <tr>
            <th>Test Name</th>
            <th>Duration (ms)</th>
            <th>Throughput (RPS)</th>
            <th>Latency P50 (ms)</th>
            <th>Latency P95 (ms)</th>
            <th>Latency P99 (ms)</th>
            <th>Error Rate (%)</th>
            <th>Memory (MB)</th>
            <th>CPU (%)</th>
        </tr>"#.to_string();

        for result in &self.results {
            html.push_str(&format!(
                "<tr>
                    <td>{}</td>
                    <td>{:.2}</td>
                    <td>{:.2}</td>
                    <td>{:.2}</td>
                    <td>{:.2}</td>
                    <td>{:.2}</td>
                    <td>{:.2}</td>
                    <td>{:.2}</td>
                    <td>{:.2}</td>
                </tr>",
                result.test_name,
                result.duration_ms,
                result.throughput_rps,
                result.latency_p50_ms,
                result.latency_p95_ms,
                result.latency_p99_ms,
                result.error_rate,
                result.memory_usage_mb,
                result.cpu_usage_percent
            ));
        }

        html.push_str("</table></body></html>");
        html
    }

    /// Generate summary statistics
    pub fn generate_summary(&self) -> serde_json::Value {
        if self.results.is_empty() {
            return serde_json::json!({"message": "No benchmark results available"});
        }

        let total_tests = self.results.len();
        let avg_throughput: f64 = self.results.iter().map(|r| r.throughput_rps).sum::<f64>() / total_tests as f64;
        let avg_latency_p50: f64 = self.results.iter().map(|r| r.latency_p50_ms).sum::<f64>() / total_tests as f64;
        let avg_error_rate: f64 = self.results.iter().map(|r| r.error_rate).sum::<f64>() / total_tests as f64;

        serde_json::json!({
            "total_tests": total_tests,
            "average_throughput_rps": avg_throughput,
            "average_latency_p50_ms": avg_latency_p50,
            "average_error_rate_percent": avg_error_rate,
            "tests": self.results.iter().map(|r| serde_json::json!({
                "test_name": r.test_name,
                "throughput_rps": r.throughput_rps,
                "latency_p50_ms": r.latency_p50_ms,
                "error_rate_percent": r.error_rate
            })).collect::<Vec<_>>()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_horizontal_scaler_creation() {
        let config = ScalingConfig::default();
        let scaler = HorizontalScaler::new(config);
        assert_eq!(scaler.instance_count(), 0);
    }

    #[test]
    fn test_add_and_remove_instance() {
        let mut scaler = HorizontalScaler::new(ScalingConfig::default());
        let instance = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
        
        scaler.add_instance(instance);
        assert_eq!(scaler.instance_count(), 1);
        assert_eq!(scaler.healthy_instance_count(), 1);
        
        assert!(scaler.remove_instance("instance-1"));
        assert_eq!(scaler.instance_count(), 0);
    }

    #[test]
    fn test_select_instance_round_robin() {
        let mut scaler = HorizontalScaler::new(ScalingConfig {
            load_balancing_strategy: LoadBalancingStrategy::RoundRobin,
            ..Default::default()
        });
        
        let instance1 = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
        let instance2 = ServiceInstance::new("instance-2".to_string(), "127.0.0.1".to_string(), 8081);
        
        scaler.add_instance(instance1);
        scaler.add_instance(instance2);
        
        let selected1 = scaler.select_instance();
        let selected2 = scaler.select_instance();
        let selected3 = scaler.select_instance();
        
        assert!(selected1.is_some());
        assert!(selected2.is_some());
        assert!(selected3.is_some());
    }

    #[test]
    fn test_multi_region_manager() {
        let config = MultiRegionConfig::default();
        let mut manager = MultiRegionManager::new(config);
        
        let instance = ServiceInstance::new("instance-1".to_string(), "127.0.0.1".to_string(), 8080);
        assert!(manager.add_instance_to_region("us-east-1", instance));
        
        let scaler = manager.get_region_scaler("us-east-1");
        assert!(scaler.is_some());
        assert_eq!(scaler.unwrap().instance_count(), 1);
    }

    #[test]
    fn test_performance_reporter() {
        let mut reporter = PerformanceReporter::new();
        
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
        assert_eq!(reporter.results.len(), 1);
        
        let summary = reporter.generate_summary();
        assert_eq!(summary["total_tests"], 1);
    }
}