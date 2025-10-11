//! Tests for the alerting functionality

use core_observability::alerting::{AlertManager, AlertRule, AlertSeverity, NotificationTarget, SLOManager, SLO};
use std::collections::HashMap;
use std::time::Duration;

#[test]
fn test_alert_manager_creation() {
    let manager = AlertManager::new();
    assert!(manager.get_rules().unwrap().is_empty());
    assert!(manager.get_active_alerts().unwrap().is_empty());
}

#[test]
fn test_add_and_remove_alert_rule() {
    let manager = AlertManager::new();
    
    let rule = AlertRule {
        id: "high_cpu_usage".to_string(),
        name: "High CPU Usage".to_string(),
        description: "Alert when CPU usage exceeds threshold".to_string(),
        severity: AlertSeverity::Critical,
        condition: "cpu_usage".to_string(),
        threshold: 80.0,
        duration: Duration::from_secs(60),
        enabled: true,
    };
    
    // Add rule
    assert!(manager.add_rule(rule).is_ok());
    assert_eq!(manager.get_rules().unwrap().len(), 1);
    
    // Remove rule
    assert!(manager.remove_rule("high_cpu_usage").unwrap());
    assert_eq!(manager.get_rules().unwrap().len(), 0);
    
    // Try to remove non-existent rule
    assert!(!manager.remove_rule("nonexistent").unwrap());
}

#[test]
fn test_evaluate_alert_rules() {
    let manager = AlertManager::new();
    
    let rule = AlertRule {
        id: "high_memory".to_string(),
        name: "High Memory Usage".to_string(),
        description: "Alert when memory usage exceeds threshold".to_string(),
        severity: AlertSeverity::Warning,
        condition: "memory_usage".to_string(),
        threshold: 85.0,
        duration: Duration::from_secs(30),
        enabled: true,
    };
    
    assert!(manager.add_rule(rule).is_ok());
    
    // Test with value below threshold - should not trigger alert
    let alerts = manager.evaluate_rules("memory_usage", 80.0).unwrap();
    assert!(alerts.is_empty());
    
    // Test with value above threshold - should trigger alert
    let alerts = manager.evaluate_rules("memory_usage", 90.0).unwrap();
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0].name, "High Memory Usage");
    assert_eq!(alerts[0].severity, AlertSeverity::Warning);
    
    // Verify alert is stored
    let active_alerts = manager.get_active_alerts().unwrap();
    assert_eq!(active_alerts.len(), 1);
}

#[test]
fn test_notification_targets() {
    let manager = AlertManager::new();
    
    let target = NotificationTarget {
        id: "slack_notifications".to_string(),
        name: "Slack Channel".to_string(),
        target_type: "slack".to_string(),
        config: {
            let mut config = HashMap::new();
            config.insert("webhook_url".to_string(), "https://hooks.slack.com/services/XXX".to_string());
            config.insert("channel".to_string(), "#alerts".to_string());
            config
        },
    };
    
    assert!(manager.add_notification_target(target).is_ok());
    
    // Try to remove target
    assert!(manager.remove_notification_target("slack_notifications").unwrap());
    
    // Try to remove non-existent target
    assert!(!manager.remove_notification_target("nonexistent").unwrap());
}

#[test]
fn test_alert_acknowledgement_and_resolution() {
    let manager = AlertManager::new();
    
    let rule = AlertRule {
        id: "disk_full".to_string(),
        name: "Disk Full".to_string(),
        description: "Alert when disk usage exceeds threshold".to_string(),
        severity: AlertSeverity::Critical,
        condition: "disk_usage".to_string(),
        threshold: 95.0,
        duration: Duration::from_secs(10),
        enabled: true,
    };
    
    assert!(manager.add_rule(rule).is_ok());
    
    // Trigger an alert
    let alerts = manager.evaluate_rules("disk_usage", 98.0).unwrap();
    assert_eq!(alerts.len(), 1);
    let alert_id = alerts[0].id.clone();
    
    // Acknowledge the alert
    assert!(manager.acknowledge_alert(&alert_id).unwrap());
    
    // Verify alert status changed
    let active_alerts = manager.get_active_alerts().unwrap();
    // Note: Acknowledged alerts are still considered "active" in our implementation
    assert!(!active_alerts.is_empty());
    
    // Resolve the alert
    assert!(manager.resolve_alert(&alert_id).unwrap());
    
    // Verify alert is no longer active
    let active_alerts = manager.get_active_alerts().unwrap();
    // In our implementation, resolved alerts are no longer in the active alerts list
    assert!(active_alerts.is_empty());
}

#[test]
fn test_slo_manager() {
    let manager = SLOManager::new();
    
    let slo = SLO {
        id: "api_availability".to_string(),
        name: "API Availability".to_string(),
        description: "99.9% of requests should succeed".to_string(),
        target: 99.9,
        window: Duration::from_secs(3600),
        metric: "http_request_success".to_string(),
        labels: HashMap::new(),
    };
    
    // Add SLO
    assert!(manager.add_slo(slo).is_ok());
    
    // Record SLI measurements
    assert!(manager.record_sli("api_availability", 999, 1000).is_ok());
    assert!(manager.record_sli("api_availability", 998, 1000).is_ok());
    
    // Get current SLI
    let current_sli = manager.get_current_sli("api_availability").unwrap().unwrap();
    assert_eq!(current_sli, 0.998);
    
    // Check if SLO is violated
    let is_violated = manager.is_slo_violated("api_availability").unwrap().unwrap();
    assert!(is_violated); // 99.8% < 99.9% target
    
    // Remove SLO
    assert!(manager.remove_slo("api_availability").unwrap());
    
    // Try to remove non-existent SLO
    assert!(!manager.remove_slo("nonexistent").unwrap());
}

#[test]
fn test_slo_with_no_measurements() {
    let manager = SLOManager::new();
    
    let slo = SLO {
        id: "response_time".to_string(),
        name: "Response Time".to_string(),
        description: "95% of requests should complete within 200ms".to_string(),
        target: 95.0,
        window: Duration::from_secs(3600),
        metric: "http_response_time".to_string(),
        labels: HashMap::new(),
    };
    
    assert!(manager.add_slo(slo).is_ok());
    
    // Check current SLI when no measurements exist
    let current_sli = manager.get_current_sli("response_time").unwrap();
    assert!(current_sli.is_none());
    
    // Check SLO violation when no measurements exist
    let is_violated = manager.is_slo_violated("response_time").unwrap();
    assert!(is_violated.is_none());
}

#[test]
fn test_nonexistent_slo() {
    let manager = SLOManager::new();
    
    // Try to record SLI for non-existent SLO
    let result = manager.record_sli("nonexistent", 100, 100);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("SLO not found"));
    
    // Try to check violation for non-existent SLO
    let result = manager.is_slo_violated("nonexistent");
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("SLO not found"));
}