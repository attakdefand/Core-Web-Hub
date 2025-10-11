//! Integration tests for Q4 2027 Monitoring & Alerting features

use core_observability::alerting::{AlertManager, AlertRule, AlertSeverity, SLOManager, SLO};
use core_observability::log_aggregation::{LogAggregator, LogEntry, LogAggregationConfig, AnomalyDetector};
use core_observability::dashboard::{DashboardManager, Dashboard, DashboardPanel, PanelType, IncidentManager};
use std::collections::HashMap;
use std::time::Duration;

#[test]
fn test_alerting_system_integration() {
    // Create alert manager
    let alert_manager = AlertManager::new();
    
    // Add alert rules
    let cpu_rule = AlertRule {
        id: "high-cpu".to_string(),
        name: "High CPU Usage".to_string(),
        description: "Alert when CPU usage exceeds 80%".to_string(),
        severity: AlertSeverity::Warning,
        condition: "cpu_usage".to_string(),
        threshold: 80.0,
        duration: Duration::from_secs(60),
        enabled: true,
    };
    
    let memory_rule = AlertRule {
        id: "high-memory".to_string(),
        name: "High Memory Usage".to_string(),
        description: "Alert when memory usage exceeds 85%".to_string(),
        severity: AlertSeverity::Critical,
        condition: "memory_usage".to_string(),
        threshold: 85.0,
        duration: Duration::from_secs(30),
        enabled: true,
    };
    
    assert!(alert_manager.add_rule(cpu_rule).is_ok());
    assert!(alert_manager.add_rule(memory_rule).is_ok());
    
    // Evaluate rules
    let cpu_alerts = alert_manager.evaluate_rules("cpu_usage", 85.0).unwrap();
    assert_eq!(cpu_alerts.len(), 1);
    assert_eq!(cpu_alerts[0].severity, AlertSeverity::Warning);
    
    let memory_alerts = alert_manager.evaluate_rules("memory_usage", 90.0).unwrap();
    assert_eq!(memory_alerts.len(), 1);
    assert_eq!(memory_alerts[0].severity, AlertSeverity::Critical);
    
    // Check active alerts
    let active_alerts = alert_manager.get_active_alerts().unwrap();
    assert_eq!(active_alerts.len(), 2);
}

#[test]
fn test_log_aggregation_and_anomaly_detection() {
    // Create log aggregator
    let config = LogAggregationConfig {
        max_entries: 1000,
        retention_period: Duration::from_secs(3600),
    };
    
    let aggregator = LogAggregator::new(config);
    let detector = AnomalyDetector::new(std::sync::Arc::new(aggregator.clone()));
    
    // Add log patterns for anomaly detection
    let error_pattern = core_observability::log_aggregation::LogPattern {
        id: "error-pattern".to_string(),
        name: "Error Pattern".to_string(),
        pattern: "ERROR".to_string(),
        severity: "high".to_string(),
        enabled: true,
    };
    
    assert!(detector.add_pattern(error_pattern).is_ok());
    
    // Add log entries
    let error_entry = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "ERROR".to_string(),
        target: "database".to_string(),
        message: "Database connection ERROR".to_string(),
        fields: HashMap::new(),
    };
    
    let info_entry = LogEntry {
        timestamp: chrono::Utc::now(),
        level: "INFO".to_string(),
        target: "api".to_string(),
        message: "Request processed successfully".to_string(),
        fields: HashMap::new(),
    };
    
    assert!(aggregator.add_entry(error_entry).is_ok());
    assert!(aggregator.add_entry(info_entry).is_ok());
    
    // Detect anomalies
    let anomalies = detector.detect_anomalies(Duration::from_secs(60)).unwrap();
    assert_eq!(anomalies.len(), 1);
    assert!(anomalies[0].message.contains("ERROR"));
    
    // Check log statistics
    let stats = aggregator.get_statistics().unwrap();
    assert_eq!(stats.get("ERROR"), Some(&1));
    assert_eq!(stats.get("INFO"), Some(&1));
    assert_eq!(stats.get("total"), Some(&2));
}

#[test]
fn test_slo_tracking_and_violation() {
    // Create SLO manager
    let slo_manager = SLOManager::new();
    
    // Add SLOs
    let availability_slo = SLO {
        id: "api-availability".to_string(),
        name: "API Availability".to_string(),
        description: "99.9% of requests should succeed".to_string(),
        target: 99.9,
        window: Duration::from_secs(3600),
        metric: "http_request_success".to_string(),
        labels: HashMap::new(),
    };
    
    let latency_slo = SLO {
        id: "response-latency".to_string(),
        name: "Response Latency".to_string(),
        description: "95% of requests should complete within 200ms".to_string(),
        target: 95.0,
        window: Duration::from_secs(3600),
        metric: "http_response_time".to_string(),
        labels: HashMap::new(),
    };
    
    assert!(slo_manager.add_slo(availability_slo).is_ok());
    assert!(slo_manager.add_slo(latency_slo).is_ok());
    
    // Record SLI measurements
    assert!(slo_manager.record_sli("api-availability", 998, 1000).is_ok()); // 99.8% availability
    assert!(slo_manager.record_sli("response-latency", 960, 1000).is_ok()); // 96% within target
    
    // Check current SLIs
    let availability_sli = slo_manager.get_current_sli("api-availability").unwrap().unwrap();
    assert_eq!(availability_sli, 0.998);
    
    let latency_sli = slo_manager.get_current_sli("response-latency").unwrap().unwrap();
    assert_eq!(latency_sli, 0.96);
    
    // Check SLO violations
    let availability_violated = slo_manager.is_slo_violated("api-availability").unwrap().unwrap();
    assert!(availability_violated); // 99.8% < 99.9%
    
    let latency_violated = slo_manager.is_slo_violated("response-latency").unwrap().unwrap();
    assert!(!latency_violated); // 96% >= 95%
}

#[test]
fn test_dashboard_creation_and_rendering() {
    // Create dashboard manager
    let dashboard_manager = DashboardManager::new();
    
    // Create panels
    let cpu_panel = DashboardPanel {
        id: "cpu-panel".to_string(),
        title: "CPU Usage".to_string(),
        panel_type: PanelType::Graph,
        datasource: "prometheus".to_string(),
        query: "rate(cpu_usage[5m])".to_string(),
        options: HashMap::new(),
    };
    
    let memory_panel = DashboardPanel {
        id: "memory-panel".to_string(),
        title: "Memory Usage".to_string(),
        panel_type: PanelType::Gauge,
        datasource: "prometheus".to_string(),
        query: "memory_usage_percent".to_string(),
        options: HashMap::new(),
    };
    
    let logs_panel = DashboardPanel {
        id: "logs-panel".to_string(),
        title: "Recent Logs".to_string(),
        panel_type: PanelType::Log,
        datasource: "loki".to_string(),
        query: "{job=\"app\"}".to_string(),
        options: HashMap::new(),
    };
    
    // Create dashboard
    let dashboard = Dashboard {
        id: "system-monitoring".to_string(),
        name: "System Monitoring".to_string(),
        description: "Comprehensive system monitoring dashboard".to_string(),
        panels: vec![cpu_panel, memory_panel, logs_panel],
        refresh_interval: Duration::from_secs(30),
    };
    
    assert!(dashboard_manager.add_dashboard(dashboard).is_ok());
    
    // Generate HTML
    let html = dashboard_manager.generate_dashboard_html("system-monitoring").unwrap();
    assert!(html.contains("<title>System Monitoring</title>"));
    assert!(html.contains("<h1>System Monitoring</h1>"));
    assert!(html.contains("<div class=\"panel-title\">CPU Usage</div>"));
    assert!(html.contains("<div class=\"panel-title\">Memory Usage</div>"));
    assert!(html.contains("<div class=\"panel-title\">Recent Logs</div>"));
    
    // Generate panel data
    let cpu_data = dashboard_manager.generate_panel_data("system-monitoring", "cpu-panel").unwrap();
    assert!(cpu_data.is_object());
    assert_eq!(cpu_data.get("type").unwrap(), "timeseries");
    
    let memory_data = dashboard_manager.generate_panel_data("system-monitoring", "memory-panel").unwrap();
    assert!(memory_data.is_object());
    assert_eq!(memory_data.get("type").unwrap(), "gauge");
    
    let logs_data = dashboard_manager.generate_panel_data("system-monitoring", "logs-panel").unwrap();
    assert!(logs_data.is_object());
    assert_eq!(logs_data.get("type").unwrap(), "logs");
}

#[test]
fn test_incident_management_workflow() {
    // Create incident manager
    let incident_manager = IncidentManager::new(
        core_observability::dashboard::IncidentResponseConfig::default()
    );
    
    // Create incident from alert
    let incident_id = incident_manager.create_incident(
        "High Memory Usage Alert",
        "Memory usage has exceeded 85% threshold for 30 seconds",
        "high"
    ).unwrap();
    
    assert!(!incident_id.is_empty());
    
    // Check active incidents
    let incidents = incident_manager.get_active_incidents().unwrap();
    assert_eq!(incidents.len(), 1);
    assert_eq!(incidents[0].title, "High Memory Usage Alert");
    assert_eq!(incidents[0].status, "active");
    
    // Acknowledge incident
    assert!(incident_manager.acknowledge_incident(&incident_id, "ops-team").unwrap());
    
    let incident = incident_manager.get_incident(&incident_id).unwrap().unwrap();
    assert_eq!(incident.status, "acknowledged");
    assert_eq!(incident.assignee.unwrap(), "ops-team");
    
    // Resolve incident
    assert!(incident_manager.resolve_incident(&incident_id).unwrap());
    
    let incident = incident_manager.get_incident(&incident_id).unwrap().unwrap();
    assert_eq!(incident.status, "resolved");
    
    // Check that incident is no longer active
    let incidents = incident_manager.get_active_incidents().unwrap();
    assert_eq!(incidents.len(), 0);
}

#[test]
fn test_complete_monitoring_workflow() {
    // This test demonstrates a complete workflow combining all monitoring features
    
    // 1. Set up alerting
    let alert_manager = AlertManager::new();
    let slo_manager = SLOManager::new();
    let dashboard_manager = DashboardManager::new();
    let incident_manager = IncidentManager::new(
        core_observability::dashboard::IncidentResponseConfig::default()
    );
    
    // 2. Configure alert rules
    let high_error_rate_rule = AlertRule {
        id: "high-error-rate".to_string(),
        name: "High Error Rate".to_string(),
        description: "Alert when error rate exceeds 5%".to_string(),
        severity: AlertSeverity::Critical,
        condition: "error_rate".to_string(),
        threshold: 5.0,
        duration: Duration::from_secs(60),
        enabled: true,
    };
    
    assert!(alert_manager.add_rule(high_error_rate_rule).is_ok());
    
    // 3. Set up SLOs
    let error_budget_slo = SLO {
        id: "error-budget".to_string(),
        name: "Error Budget".to_string(),
        description: "Maintain 99.5% success rate".to_string(),
        target: 99.5,
        window: Duration::from_secs(86400), // 24 hours
        metric: "http_request_success".to_string(),
        labels: HashMap::new(),
    };
    
    assert!(slo_manager.add_slo(error_budget_slo).is_ok());
    
    // 4. Create dashboard
    let error_rate_panel = DashboardPanel {
        id: "error-rate-panel".to_string(),
        title: "Error Rate".to_string(),
        panel_type: PanelType::Graph,
        datasource: "prometheus".to_string(),
        query: "rate(http_requests_total{status=~\"5..\"}[5m]) / rate(http_requests_total[5m])".to_string(),
        options: HashMap::new(),
    };
    
    let dashboard = Dashboard {
        id: "error-monitoring".to_string(),
        name: "Error Monitoring".to_string(),
        description: "Monitor application error rates".to_string(),
        panels: vec![error_rate_panel],
        refresh_interval: Duration::from_secs(30),
    };
    
    assert!(dashboard_manager.add_dashboard(dashboard).is_ok());
    
    // 5. Simulate monitoring scenario
    // Record some metrics that would trigger alerts
    let alerts = alert_manager.evaluate_rules("error_rate", 7.5).unwrap();
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0].severity, AlertSeverity::Critical);
    
    // Record SLI measurements that show SLO violation
    assert!(slo_manager.record_sli("error-budget", 9940, 10000).is_ok()); // 99.4% success rate
    
    let sli_violated = slo_manager.is_slo_violated("error-budget").unwrap().unwrap();
    assert!(sli_violated); // 99.4% < 99.5%
    
    // 6. Create incident from alert
    let incident_id = incident_manager.create_incident(
        "High Error Rate Detected",
        "Error rate has exceeded 5% threshold, SLO is being violated",
        "high"
    ).unwrap();
    
    // 7. Generate dashboard HTML
    let html = dashboard_manager.generate_dashboard_html("error-monitoring").unwrap();
    assert!(html.contains("<title>Error Monitoring</title>"));
    
    // 8. Generate panel data
    let panel_data = dashboard_manager.generate_panel_data("error-monitoring", "error-rate-panel").unwrap();
    assert!(panel_data.is_object());
    
    // 9. Verify all components work together
    assert_eq!(alert_manager.get_active_alerts().unwrap().len(), 1);
    assert!(slo_manager.get_current_sli("error-budget").unwrap().is_some());
    assert_eq!(incident_manager.get_active_incidents().unwrap().len(), 1);
    
    // 10. Resolve incident
    assert!(incident_manager.resolve_incident(&incident_id).unwrap());
    assert_eq!(incident_manager.get_active_incidents().unwrap().len(), 0);
    
    println!("Complete monitoring workflow test passed!");
}