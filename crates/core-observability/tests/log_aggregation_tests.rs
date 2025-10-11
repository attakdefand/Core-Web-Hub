//! Tests for the log aggregation functionality

use core_observability::log_aggregation::{LogAggregator, LogEntry, LogAggregationConfig, AnomalyDetector, LogPattern};
use std::collections::HashMap;
use std::time::Duration;

#[test]
fn test_log_aggregator_creation() {
    let config = LogAggregationConfig {
        max_entries: 1000,
        retention_period: Duration::from_secs(3600),
    };
    
    let aggregator = LogAggregator::new(config);
    assert!(aggregator.get_entries().unwrap().is_empty());
}

#[test]
fn test_add_and_retrieve_log_entries() {
    let aggregator = LogAggregator::new(LogAggregationConfig::default());
    
    let entry = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "INFO".to_string(),
        target: "test_module".to_string(),
        message: "Test log message".to_string(),
        fields: HashMap::new(),
    };
    
    assert!(aggregator.add_entry(entry).is_ok());
    assert_eq!(aggregator.get_entries().unwrap().len(), 1);
}

#[test]
fn test_filter_log_entries_by_level() {
    let aggregator = LogAggregator::new(LogAggregationConfig::default());
    
    let info_entry = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "INFO".to_string(),
        target: "test_module".to_string(),
        message: "Info message".to_string(),
        fields: HashMap::new(),
    };
    
    let error_entry = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "ERROR".to_string(),
        target: "test_module".to_string(),
        message: "Error message".to_string(),
        fields: HashMap::new(),
    };
    
    assert!(aggregator.add_entry(info_entry).is_ok());
    assert!(aggregator.add_entry(error_entry).is_ok());
    
    assert_eq!(aggregator.get_entries_by_level("INFO").unwrap().len(), 1);
    assert_eq!(aggregator.get_entries_by_level("ERROR").unwrap().len(), 1);
    assert_eq!(aggregator.get_entries_by_level("DEBUG").unwrap().len(), 0);
}

#[test]
fn test_filter_log_entries_by_target() {
    let aggregator = LogAggregator::new(LogAggregationConfig::default());
    
    let entry1 = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "INFO".to_string(),
        target: "module_a".to_string(),
        message: "Message from module A".to_string(),
        fields: HashMap::new(),
    };
    
    let entry2 = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "INFO".to_string(),
        target: "module_b".to_string(),
        message: "Message from module B".to_string(),
        fields: HashMap::new(),
    };
    
    assert!(aggregator.add_entry(entry1).is_ok());
    assert!(aggregator.add_entry(entry2).is_ok());
    
    assert_eq!(aggregator.get_entries_by_target("module_a").unwrap().len(), 1);
    assert_eq!(aggregator.get_entries_by_target("module_b").unwrap().len(), 1);
    assert_eq!(aggregator.get_entries_by_target("module_c").unwrap().len(), 0);
}

#[test]
fn test_search_log_entries() {
    let aggregator = LogAggregator::new(LogAggregationConfig::default());
    
    let entry1 = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "INFO".to_string(),
        target: "test_module".to_string(),
        message: "This is a test message for searching".to_string(),
        fields: HashMap::new(),
    };
    
    let entry2 = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "INFO".to_string(),
        target: "test_module".to_string(),
        message: "Another log entry with different content".to_string(),
        fields: HashMap::new(),
    };
    
    assert!(aggregator.add_entry(entry1).is_ok());
    assert!(aggregator.add_entry(entry2).is_ok());
    
    assert_eq!(aggregator.search_entries("test").unwrap().len(), 1);
    assert_eq!(aggregator.search_entries("log").unwrap().len(), 1);
    assert_eq!(aggregator.search_entries("nonexistent").unwrap().len(), 0);
}

#[test]
fn test_log_statistics() {
    let aggregator = LogAggregator::new(LogAggregationConfig::default());
    
    let entries = vec![
        LogEntry {
            timestamp: chrono::Utc::now(),
            level: "INFO".to_string(),
            target: "module_a".to_string(),
            message: "Info message".to_string(),
            fields: HashMap::new(),
        },
        LogEntry {
            timestamp: chrono::Utc::now(),
            level: "ERROR".to_string(),
            target: "module_a".to_string(),
            message: "Error message".to_string(),
            fields: HashMap::new(),
        },
        LogEntry {
            timestamp: chrono::Utc::now(),
            level: "INFO".to_string(),
            target: "module_b".to_string(),
            message: "Another info message".to_string(),
            fields: HashMap::new(),
        },
    ];
    
    for entry in entries {
        assert!(aggregator.add_entry(entry).is_ok());
    }
    
    let stats = aggregator.get_statistics().unwrap();
    assert_eq!(stats.get("INFO"), Some(&2));
    assert_eq!(stats.get("ERROR"), Some(&1));
    assert_eq!(stats.get("total"), Some(&3));
}

#[test]
fn test_error_rate_calculation() {
    let aggregator = LogAggregator::new(LogAggregationConfig::default());
    
    // Add some entries from 30 seconds ago
    let past_time = chrono::Utc::now() - chrono::Duration::seconds(30);
    
    let entries = vec![
        LogEntry {
            timestamp: past_time,
            level: "INFO".to_string(),
            target: "test".to_string(),
            message: "Info message".to_string(),
            fields: HashMap::new(),
        },
        LogEntry {
            timestamp: past_time,
            level: "ERROR".to_string(),
            target: "test".to_string(),
            message: "Error message".to_string(),
            fields: HashMap::new(),
        },
        LogEntry {
            timestamp: past_time,
            level: "INFO".to_string(),
            target: "test".to_string(),
            message: "Another info message".to_string(),
            fields: HashMap::new(),
        },
    ];
    
    for entry in entries {
        assert!(aggregator.add_entry(entry).is_ok());
    }
    
    // Calculate error rate for last 60 seconds (should include all entries)
    let error_rate = aggregator.get_error_rate(Duration::from_secs(60)).unwrap();
    assert_eq!(error_rate, 1.0/3.0); // 1 error out of 3 total
    
    // Calculate error rate for last 15 seconds (should include no entries)
    let error_rate = aggregator.get_error_rate(Duration::from_secs(15)).unwrap();
    assert_eq!(error_rate, 0.0); // No entries in this time period
}

#[test]
fn test_anomaly_detector() {
    let aggregator = LogAggregator::new(LogAggregationConfig::default());
    let detector = AnomalyDetector::new(std::sync::Arc::new(aggregator));
    
    let pattern = LogPattern {
        id: "error_pattern".to_string(),
        name: "Error Pattern".to_string(),
        pattern: "Database connection failed".to_string(), // Match the actual log message
        severity: "high".to_string(),
        enabled: true,
    };
    
    assert!(detector.add_pattern(pattern).is_ok());
    
    // Add some log entries directly to the aggregator
    let entry = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "ERROR".to_string(),
        target: "database".to_string(),
        message: "Database connection failed - retrying".to_string(),
        fields: HashMap::new(),
    };
    
    // We need to access the aggregator through the detector's public interface
    // Since we made the field public, we can access it directly now
    assert!(detector.aggregator.add_entry(entry).is_ok());
    
    // Detect anomalies in the last 60 seconds
    let anomalies = detector.detect_anomalies(Duration::from_secs(60)).unwrap();
    assert_eq!(anomalies.len(), 1);
    assert!(anomalies[0].message.contains("Database connection failed"));
    
    // Remove pattern
    assert!(detector.remove_pattern("error_pattern").unwrap());
    
    // Try to remove non-existent pattern
    assert!(!detector.remove_pattern("nonexistent").unwrap());
}
