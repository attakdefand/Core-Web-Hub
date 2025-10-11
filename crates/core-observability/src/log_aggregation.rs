//! Log aggregation and analysis utilities

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, RwLock};
use tracing::{info, warn};

/// Log entry structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub level: String,
    pub target: String,
    pub message: String,
    pub fields: HashMap<String, serde_json::Value>,
}

/// Log aggregation configuration
#[derive(Debug, Clone)]
pub struct LogAggregationConfig {
    pub max_entries: usize,
    pub retention_period: std::time::Duration,
}

impl Default for LogAggregationConfig {
    fn default() -> Self {
        Self {
            max_entries: 10000,
            retention_period: std::time::Duration::from_secs(3600), // 1 hour
        }
    }
}

/// Log aggregator for collecting and analyzing logs
pub struct LogAggregator {
    entries: Arc<RwLock<VecDeque<LogEntry>>>,
    config: LogAggregationConfig,
}

impl LogAggregator {
    /// Create a new log aggregator
    pub fn new(config: LogAggregationConfig) -> Self {
        Self {
            entries: Arc::new(RwLock::new(VecDeque::new())),
            config,
        }
    }

    /// Add a log entry to the aggregator
    pub fn add_entry(&self, entry: LogEntry) -> Result<(), String> {
        let mut entries = self.entries.write().map_err(|_| "Failed to acquire write lock")?;
        
        // Add the new entry
        entries.push_back(entry);
        
        // Remove old entries if we exceed the max count
        while entries.len() > self.config.max_entries {
            entries.pop_front();
        }
        
        // Remove entries older than retention period
        let cutoff_time = chrono::Utc::now() - chrono::Duration::from_std(self.config.retention_period)
            .map_err(|_| "Failed to convert duration")?;
            
        while let Some(entry) = entries.front() {
            if entry.timestamp < cutoff_time {
                entries.pop_front();
            } else {
                break;
            }
        }
        
        Ok(())
    }

    /// Get all log entries
    pub fn get_entries(&self) -> Result<Vec<LogEntry>, String> {
        let entries = self.entries.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(entries.iter().cloned().collect())
    }

    /// Get log entries filtered by level
    pub fn get_entries_by_level(&self, level: &str) -> Result<Vec<LogEntry>, String> {
        let entries = self.entries.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(entries
            .iter()
            .filter(|entry| entry.level == level)
            .cloned()
            .collect())
    }

    /// Get log entries filtered by target
    pub fn get_entries_by_target(&self, target: &str) -> Result<Vec<LogEntry>, String> {
        let entries = self.entries.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(entries
            .iter()
            .filter(|entry| entry.target == target)
            .cloned()
            .collect())
    }

    /// Get log entries within a time range
    pub fn get_entries_by_time_range(
        &self,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    ) -> Result<Vec<LogEntry>, String> {
        let entries = self.entries.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(entries
            .iter()
            .filter(|entry| entry.timestamp >= start && entry.timestamp <= end)
            .cloned()
            .collect())
    }

    /// Search log entries by message content
    pub fn search_entries(&self, query: &str) -> Result<Vec<LogEntry>, String> {
        let entries = self.entries.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(entries
            .iter()
            .filter(|entry| entry.message.contains(query))
            .cloned()
            .collect())
    }

    /// Get log statistics
    pub fn get_statistics(&self) -> Result<HashMap<String, usize>, String> {
        let entries = self.entries.read().map_err(|_| "Failed to acquire read lock")?;
        let mut stats = HashMap::new();
        
        for entry in entries.iter() {
            *stats.entry(entry.level.clone()).or_insert(0) += 1;
            *stats.entry(format!("target_{}", entry.target)).or_insert(0) += 1;
        }
        
        stats.insert("total".to_string(), entries.len());
        Ok(stats)
    }

    /// Get error rate (errors / total logs) in the last period
    pub fn get_error_rate(&self, period: std::time::Duration) -> Result<f64, String> {
        let entries = self.entries.read().map_err(|_| "Failed to acquire read lock")?;
        let cutoff_time = chrono::Utc::now() - chrono::Duration::from_std(period)
            .map_err(|_| "Failed to convert duration")?;
        
        let mut total_count = 0;
        let mut error_count = 0;
        
        for entry in entries.iter() {
            if entry.timestamp >= cutoff_time {
                total_count += 1;
                if entry.level == "ERROR" || entry.level == "CRITICAL" || entry.level == "FATAL" {
                    error_count += 1;
                }
            }
        }
        
        if total_count > 0 {
            Ok(error_count as f64 / total_count as f64)
        } else {
            Ok(0.0)
        }
    }
}

impl Default for LogAggregator {
    fn default() -> Self {
        Self::new(LogAggregationConfig::default())
    }
}

/// Log pattern for anomaly detection
#[derive(Debug, Clone)]
pub struct LogPattern {
    pub id: String,
    pub name: String,
    pub pattern: String, // Regex pattern
    pub severity: String,
    pub enabled: bool,
}

/// Anomaly detector for log analysis
pub struct AnomalyDetector {
    patterns: Arc<RwLock<HashMap<String, LogPattern>>>,
    pub aggregator: Arc<LogAggregator>,
}

impl AnomalyDetector {
    /// Create a new anomaly detector
    pub fn new(aggregator: Arc<LogAggregator>) -> Self {
        Self {
            patterns: Arc::new(RwLock::new(HashMap::new())),
            aggregator,
        }
    }

    /// Add a log pattern for anomaly detection
    pub fn add_pattern(&self, pattern: LogPattern) -> Result<(), String> {
        let mut patterns = self.patterns.write().map_err(|_| "Failed to acquire write lock")?;
        patterns.insert(pattern.id.clone(), pattern);
        info!("Added log pattern for anomaly detection");
        Ok(())
    }

    /// Remove a log pattern
    pub fn remove_pattern(&self, pattern_id: &str) -> Result<bool, String> {
        let mut patterns = self.patterns.write().map_err(|_| "Failed to acquire write lock")?;
        let removed = patterns.remove(pattern_id).is_some();
        if removed {
            info!("Removed log pattern: {}", pattern_id);
        }
        Ok(removed)
    }

    /// Detect anomalies in recent logs
    pub fn detect_anomalies(&self, period: std::time::Duration) -> Result<Vec<LogEntry>, String> {
        let patterns = self.patterns.read().map_err(|_| "Failed to acquire read lock")?;
        let entries = self.aggregator.get_entries()?;
        
        let cutoff_time = chrono::Utc::now() - chrono::Duration::from_std(period)
            .map_err(|_| "Failed to convert duration")?;
        
        let mut anomalies = Vec::new();
        
        for entry in entries {
            if entry.timestamp >= cutoff_time {
                for pattern in patterns.values() {
                    if !pattern.enabled {
                        continue;
                    }
                    
                    // In a real implementation, we would use regex matching
                    // For simplicity, we'll use simple string matching
                    if entry.message.contains(&pattern.pattern) {
                        warn!("Anomaly detected: {} - {}", pattern.name, entry.message);
                        anomalies.push(entry.clone());
                    }
                }
            }
        }
        
        Ok(anomalies)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_aggregator_creation() {
        let aggregator = LogAggregator::new(LogAggregationConfig::default());
        assert!(aggregator.get_entries().unwrap().is_empty());
    }

    #[test]
    fn test_add_and_retrieve_entries() {
        let aggregator = LogAggregator::new(LogAggregationConfig::default());
        
        let entry = LogEntry {
            timestamp: chrono::Utc::now(),
            level: "INFO".to_string(),
            target: "test".to_string(),
            message: "Test message".to_string(),
            fields: HashMap::new(),
        };
        
        assert!(aggregator.add_entry(entry).is_ok());
        assert_eq!(aggregator.get_entries().unwrap().len(), 1);
    }

    #[test]
    fn test_filter_entries() {
        let aggregator = LogAggregator::new(LogAggregationConfig::default());
        
        let entry1 = LogEntry {
            timestamp: chrono::Utc::now(),
            level: "INFO".to_string(),
            target: "test".to_string(),
            message: "Info message".to_string(),
            fields: HashMap::new(),
        };
        
        let entry2 = LogEntry {
            timestamp: chrono::Utc::now(),
            level: "ERROR".to_string(),
            target: "test".to_string(),
            message: "Error message".to_string(),
            fields: HashMap::new(),
        };
        
        assert!(aggregator.add_entry(entry1).is_ok());
        assert!(aggregator.add_entry(entry2).is_ok());
        
        assert_eq!(aggregator.get_entries_by_level("INFO").unwrap().len(), 1);
        assert_eq!(aggregator.get_entries_by_level("ERROR").unwrap().len(), 1);
        assert_eq!(aggregator.get_entries_by_target("test").unwrap().len(), 2);
    }

    #[test]
    fn test_search_entries() {
        let aggregator = LogAggregator::new(LogAggregationConfig::default());
        
        let entry = LogEntry {
            timestamp: chrono::Utc::now(),
            level: "INFO".to_string(),
            target: "test".to_string(),
            message: "This is a test message for searching".to_string(),
            fields: HashMap::new(),
        };
        
        assert!(aggregator.add_entry(entry).is_ok());
        assert_eq!(aggregator.search_entries("test").unwrap().len(), 1);
        assert_eq!(aggregator.search_entries("nonexistent").unwrap().len(), 0);
    }

    #[test]
    fn test_log_statistics() {
        let aggregator = LogAggregator::new(LogAggregationConfig::default());
        
        let entry1 = LogEntry {
            timestamp: chrono::Utc::now(),
            level: "INFO".to_string(),
            target: "test".to_string(),
            message: "Info message".to_string(),
            fields: HashMap::new(),
        };
        
        let entry2 = LogEntry {
            timestamp: chrono::Utc::now(),
            level: "ERROR".to_string(),
            target: "test".to_string(),
            message: "Error message".to_string(),
            fields: HashMap::new(),
        };
        
        assert!(aggregator.add_entry(entry1).is_ok());
        assert!(aggregator.add_entry(entry2).is_ok());
        
        let stats = aggregator.get_statistics().unwrap();
        assert_eq!(stats.get("INFO"), Some(&1));
        assert_eq!(stats.get("ERROR"), Some(&1));
        assert_eq!(stats.get("total"), Some(&2));
    }
}