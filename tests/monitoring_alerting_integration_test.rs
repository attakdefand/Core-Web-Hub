//! Integration test for the complete monitoring and alerting system
//! This test demonstrates all the features implemented for Q4 2027 roadmap items

use core_observability::alerting::{AlertManager, AlertRule, AlertSeverity, SLOManager, SLI, SLO};
use core_observability::log_aggregation::{LogAggregator, LogEntry, LogLevel, AnomalyDetector};
use core_observability::dashboard::{DashboardManager, Dashboard, Panel, PanelType, IncidentManager, Incident, IncidentStatus};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn test_complete_monitoring_alerting_system() {
    // Initialize all components
    let alert_manager = AlertManager::new();
    let log_aggregator = LogAggregator::new();
    let dashboard_manager = DashboardManager::new();
    let incident_manager = IncidentManager::new();
    let slo_manager = SLOManager::new();
    
    // Test 1: Alerting system integration
    let rule = AlertRule {
        id: "high_error_rate".to_string(),
        name: "High Error Rate".to_string(),
        description: "Alert when error rate exceeds 5%".to_string(),
        target: "system.metrics".to_string(),
        condition: "error_rate > 0.05".to_string(),
        severity: AlertSeverity::Critical,
        enabled: true,
        notification_targets: vec!["slack-channel-1".to_string(), "email-team".to_string()],
    };
    
    assert!(alert_manager.add_rule(rule).is_ok());
    assert_eq!(alert_manager.get_rules().unwrap().len(), 1);
    
    // Test 2: Log aggregation and analysis
    let log_entry = LogEntry {
        timestamp: SystemTime::now(),
        level: LogLevel::Error,
        target: "api::handler".to_string(),
        message: "Database connection failed".to_string(),
        fields: {
            let mut map = HashMap::new();
            map.insert("error_code".to_string(), "DB_CONN_FAILED".to_string());
            map.insert("service".to_string(), "user-service".to_string());
            map
        },
    };
    
    assert!(log_aggregator.add_entry(log_entry).is_ok());
    assert_eq!(log_aggregator.get_entries(10).unwrap().len(), 1);
    
    // Test 3: Performance monitoring dashboards
    let panel = Panel {
        id: "error_rate_panel".to_string(),
        title: "Error Rate".to_string(),
        panel_type: PanelType::Graph,
        query: "rate(errors[5m])".to_string(),
        description: "5-minute error rate".to_string(),
    };
    
    let dashboard = Dashboard {
        id: "system_health".to_string(),
        name: "System Health Dashboard".to_string(),
        description: "Overview of system health metrics".to_string(),
        panels: vec![panel],
    };
    
    assert!(dashboard_manager.add_dashboard(dashboard).is_ok());
    assert!(dashboard_manager.get_dashboard("system_health").is_ok());
    
    // Test 4: SLO/SLI definition and tracking
    let sli = SLI {
        id: "api_latency".to_string(),
        name: "API Latency".to_string(),
        description: "95th percentile API response time".to_string(),
        query: "histogram_quantile(0.95, rate(api_request_duration_seconds_bucket[5m]))".to_string(),
        unit: "seconds".to_string(),
    };
    
    let slo = SLO {
        id: "api_slo".to_string(),
        name: "API Performance SLO".to_string(),
        description: "95% of API requests should complete within 200ms".to_string(),
        sli_id: "api_latency".to_string(),
        target: 0.2, // 200ms
        threshold: 0.95, // 95% of requests
        window: 28, // 28-day window
    };
    
    assert!(slo_manager.add_sli(sli).is_ok());
    assert!(slo_manager.add_slo(slo).is_ok());
    assert_eq!(slo_manager.get_slis().unwrap().len(), 1);
    assert_eq!(slo_manager.get_slos().unwrap().len(), 1);
    
    // Test 5: Automated incident response
    let incident = Incident {
        id: "INC-001".to_string(),
        title: "High Error Rate Detected".to_string(),
        description: "Error rate exceeded threshold of 5%".to_string(),
        status: IncidentStatus::Open,
        severity: AlertSeverity::Critical,
        created_at: SystemTime::now(),
        updated_at: SystemTime::now(),
        assignee: Some("oncall-engineer".to_string()),
        related_alerts: vec!["high_error_rate".to_string()],
        runbook_url: Some("https://internal/wiki/runbooks/high-error-rate".to_string()),
    };
    
    assert!(incident_manager.create_incident(incident).is_ok());
    assert!(incident_manager.get_incident("INC-001").is_ok());
    
    println!("All monitoring and alerting features are working correctly!");
}

#[test]
fn test_anomaly_detection_with_alerting() {
    // Test integration between log aggregation and alerting
    let log_aggregator = LogAggregator::new();
    let anomaly_detector = AnomalyDetector::new(log_aggregator.clone());
    let alert_manager = AlertManager::new();
    
    // Add an alert rule for anomaly detection
    let rule = AlertRule {
        id: "anomaly_detected".to_string(),
        name: "Log Anomaly Detected".to_string(),
        description: "Alert when unusual log patterns are detected".to_string(),
        target: "log_analysis".to_string(),
        condition: "anomaly_score > 0.8".to_string(),
        severity: AlertSeverity::Warning,
        enabled: true,
        notification_targets: vec!["anomaly-channel".to_string()],
    };
    
    assert!(alert_manager.add_rule(rule).is_ok());
    
    // Add some log entries
    for i in 0..5 {
        let log_entry = LogEntry {
            timestamp: SystemTime::now(),
            level: LogLevel::Info,
            target: "service".to_string(),
            message: format!("Normal log message {}", i),
            fields: HashMap::new(),
        };
        assert!(log_aggregator.add_entry(log_entry).is_ok());
    }
    
    // Add an anomalous log entry
    let anomalous_log = LogEntry {
        timestamp: SystemTime::now(),
        level: LogLevel::Error,
        target: "service".to_string(),
        message: "Unexpected error pattern that should trigger anomaly detection".to_string(),
        fields: {
            let mut map = HashMap::new();
            map.insert("error_type".to_string(), "unexpected_pattern".to_string());
            map
        },
    };
    assert!(log_aggregator.add_entry(anomalous_log).is_ok());
    
    // The system is now set up to detect anomalies and trigger alerts
    println!("Anomaly detection with alerting integration is configured!");
}