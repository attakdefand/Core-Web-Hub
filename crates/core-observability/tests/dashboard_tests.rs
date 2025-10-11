//! Tests for the dashboard and monitoring functionality

use core_observability::dashboard::{DashboardManager, Dashboard, DashboardPanel, PanelType, IncidentManager, IncidentResponseConfig};
use std::collections::HashMap;
use std::time::Duration;

#[test]
fn test_dashboard_manager_creation() {
    let manager = DashboardManager::new();
    assert!(manager.get_all_dashboards().unwrap().is_empty());
}

#[test]
fn test_add_and_get_dashboard() {
    let manager = DashboardManager::new();
    
    let dashboard = Dashboard {
        id: "system-overview".to_string(),
        name: "System Overview".to_string(),
        description: "Overview of system metrics".to_string(),
        panels: vec![],
        refresh_interval: Duration::from_secs(30),
    };
    
    assert!(manager.add_dashboard(dashboard).is_ok());
    assert_eq!(manager.get_all_dashboards().unwrap().len(), 1);
    
    let retrieved = manager.get_dashboard("system-overview").unwrap().unwrap();
    assert_eq!(retrieved.name, "System Overview");
    assert_eq!(retrieved.description, "Overview of system metrics");
}

#[test]
fn test_remove_dashboard() {
    let manager = DashboardManager::new();
    
    let dashboard = Dashboard {
        id: "test-dashboard".to_string(),
        name: "Test Dashboard".to_string(),
        description: "A test dashboard".to_string(),
        panels: vec![],
        refresh_interval: Duration::from_secs(30),
    };
    
    assert!(manager.add_dashboard(dashboard).is_ok());
    assert_eq!(manager.get_all_dashboards().unwrap().len(), 1);
    
    assert!(manager.remove_dashboard("test-dashboard").unwrap());
    assert_eq!(manager.get_all_dashboards().unwrap().len(), 0);
    
    // Try to remove non-existent dashboard
    assert!(!manager.remove_dashboard("nonexistent").unwrap());
}

#[test]
fn test_update_dashboard() {
    let manager = DashboardManager::new();
    
    let mut dashboard = Dashboard {
        id: "test-dashboard".to_string(),
        name: "Test Dashboard".to_string(),
        description: "A test dashboard".to_string(),
        panels: vec![],
        refresh_interval: Duration::from_secs(30),
    };
    
    assert!(manager.add_dashboard(dashboard.clone()).is_ok());
    
    // Update the dashboard
    dashboard.name = "Updated Dashboard".to_string();
    dashboard.description = "An updated dashboard".to_string();
    
    assert!(manager.update_dashboard(dashboard).is_ok());
    
    let updated = manager.get_dashboard("test-dashboard").unwrap().unwrap();
    assert_eq!(updated.name, "Updated Dashboard");
    assert_eq!(updated.description, "An updated dashboard");
}

#[test]
fn test_dashboard_with_panels() {
    let manager = DashboardManager::new();
    
    let panel = DashboardPanel {
        id: "cpu-panel".to_string(),
        title: "CPU Usage".to_string(),
        panel_type: PanelType::Graph,
        datasource: "prometheus".to_string(),
        query: "rate(cpu_usage[5m])".to_string(),
        options: {
            let mut options = HashMap::new();
            options.insert("yAxisLabel".to_string(), serde_json::Value::String("Percentage".to_string()));
            options.insert("color".to_string(), serde_json::Value::String("#ff0000".to_string()));
            options
        },
    };
    
    let dashboard = Dashboard {
        id: "system-metrics".to_string(),
        name: "System Metrics".to_string(),
        description: "System performance metrics".to_string(),
        panels: vec![panel],
        refresh_interval: Duration::from_secs(60),
    };
    
    assert!(manager.add_dashboard(dashboard).is_ok());
    assert_eq!(manager.get_all_dashboards().unwrap().len(), 1);
    
    let retrieved = manager.get_dashboard("system-metrics").unwrap().unwrap();
    assert_eq!(retrieved.panels.len(), 1);
    assert_eq!(retrieved.panels[0].title, "CPU Usage");
    assert_eq!(retrieved.panels[0].panel_type, PanelType::Graph);
}

#[test]
fn test_generate_dashboard_html() {
    let manager = DashboardManager::new();
    
    let panel1 = DashboardPanel {
        id: "graph-panel".to_string(),
        title: "Request Rate".to_string(),
        panel_type: PanelType::Graph,
        datasource: "prometheus".to_string(),
        query: "rate(http_requests_total[5m])".to_string(),
        options: HashMap::new(),
    };
    
    let panel2 = DashboardPanel {
        id: "gauge-panel".to_string(),
        title: "Memory Usage".to_string(),
        panel_type: PanelType::Gauge,
        datasource: "prometheus".to_string(),
        query: "memory_usage_percent".to_string(),
        options: HashMap::new(),
    };
    
    let dashboard = Dashboard {
        id: "performance-dashboard".to_string(),
        name: "Performance Dashboard".to_string(),
        description: "Application performance metrics".to_string(),
        panels: vec![panel1, panel2],
        refresh_interval: Duration::from_secs(30),
    };
    
    assert!(manager.add_dashboard(dashboard).is_ok());
    
    let html = manager.generate_dashboard_html("performance-dashboard").unwrap();
    assert!(html.contains("<title>Performance Dashboard</title>"));
    assert!(html.contains("<h1>Performance Dashboard</h1>"));
    assert!(html.contains("<div class=\"panel-title\">Request Rate</div>"));
    assert!(html.contains("<div class=\"panel-title\">Memory Usage</div>"));
    assert!(html.contains("<div>Graph visualization for: rate(http_requests_total[5m])</div>"));
    assert!(html.contains("<div>Gauge visualization for: memory_usage_percent</div>"));
}

#[test]
fn test_generate_panel_data() {
    let manager = DashboardManager::new();
    
    let panel = DashboardPanel {
        id: "test-panel".to_string(),
        title: "Test Panel".to_string(),
        panel_type: PanelType::Graph,
        datasource: "prometheus".to_string(),
        query: "test_metric".to_string(),
        options: HashMap::new(),
    };
    
    let dashboard = Dashboard {
        id: "test-dashboard".to_string(),
        name: "Test Dashboard".to_string(),
        description: "A test dashboard".to_string(),
        panels: vec![panel],
        refresh_interval: Duration::from_secs(30),
    };
    
    assert!(manager.add_dashboard(dashboard).is_ok());
    
    let data = manager.generate_panel_data("test-dashboard", "test-panel").unwrap();
    assert!(data.is_object());
    assert_eq!(data.get("type").unwrap(), "timeseries");
    assert!(data.get("data").unwrap().is_array());
}

#[test]
fn test_generate_panel_data_for_different_types() {
    let manager = DashboardManager::new();
    
    let panels = vec![
        DashboardPanel {
            id: "graph-panel".to_string(),
            title: "Graph".to_string(),
            panel_type: PanelType::Graph,
            datasource: "prometheus".to_string(),
            query: "test_metric".to_string(),
            options: HashMap::new(),
        },
        DashboardPanel {
            id: "gauge-panel".to_string(),
            title: "Gauge".to_string(),
            panel_type: PanelType::Gauge,
            datasource: "prometheus".to_string(),
            query: "test_metric".to_string(),
            options: HashMap::new(),
        },
        DashboardPanel {
            id: "table-panel".to_string(),
            title: "Table".to_string(),
            panel_type: PanelType::Table,
            datasource: "prometheus".to_string(),
            query: "test_metric".to_string(),
            options: HashMap::new(),
        },
        DashboardPanel {
            id: "log-panel".to_string(),
            title: "Log".to_string(),
            panel_type: PanelType::Log,
            datasource: "loki".to_string(),
            query: "test_log_query".to_string(),
            options: HashMap::new(),
        },
    ];
    
    let dashboard = Dashboard {
        id: "multi-type-dashboard".to_string(),
        name: "Multi-Type Dashboard".to_string(),
        description: "Dashboard with different panel types".to_string(),
        panels,
        refresh_interval: Duration::from_secs(30),
    };
    
    assert!(manager.add_dashboard(dashboard).is_ok());
    
    // Test each panel type
    for panel_type in &["graph-panel", "gauge-panel", "table-panel", "log-panel"] {
        let data = manager.generate_panel_data("multi-type-dashboard", panel_type);
        assert!(data.is_ok());
        assert!(data.unwrap().is_object());
    }
}

#[test]
fn test_incident_manager_creation() {
    let config = IncidentResponseConfig {
        auto_create_tickets: true,
        notification_channels: vec!["slack".to_string(), "email".to_string()],
        escalation_policy: "standard".to_string(),
        runbooks: HashMap::new(),
    };
    
    let manager = IncidentManager::new(config);
    assert!(manager.get_active_incidents().unwrap().is_empty());
}

#[test]
fn test_create_and_manage_incident() {
    let config = IncidentResponseConfig {
        auto_create_tickets: true,
        notification_channels: vec!["slack".to_string(), "email".to_string()],
        escalation_policy: "standard".to_string(),
        runbooks: HashMap::new(),
    };
    
    let manager = IncidentManager::new(config);
    
    let incident_id = manager.create_incident(
        "Database Connection Failure",
        "Unable to connect to primary database",
        "high"
    ).unwrap();
    
    assert!(!incident_id.is_empty());
    assert!(incident_id.starts_with("INC-"));
    
    // Check that incident is active
    let incidents = manager.get_active_incidents().unwrap();
    assert_eq!(incidents.len(), 1);
    assert_eq!(incidents[0].title, "Database Connection Failure");
    assert_eq!(incidents[0].status, "active");
    
    // Acknowledge the incident
    assert!(manager.acknowledge_incident(&incident_id, "john.doe").unwrap());
    
    let incident = manager.get_incident(&incident_id).unwrap().unwrap();
    assert_eq!(incident.status, "acknowledged");
    assert_eq!(incident.assignee.unwrap(), "john.doe");
    assert!(incident.acknowledged_at.is_some());
    
    // Resolve the incident
    assert!(manager.resolve_incident(&incident_id).unwrap());
    
    let incident = manager.get_incident(&incident_id).unwrap().unwrap();
    assert_eq!(incident.status, "resolved");
    assert!(incident.resolved_at.is_some());
    
    // Check that incident is no longer active
    let incidents = manager.get_active_incidents().unwrap();
    assert_eq!(incidents.len(), 0);
}

#[test]
fn test_nonexistent_incident() {
    let config = IncidentResponseConfig {
        auto_create_tickets: true,
        notification_channels: vec!["slack".to_string(), "email".to_string()],
        escalation_policy: "standard".to_string(),
        runbooks: HashMap::new(),
    };
    
    let manager = IncidentManager::new(config);
    
    // Try to acknowledge non-existent incident
    assert!(!manager.acknowledge_incident("nonexistent", "user").unwrap());
    
    // Try to resolve non-existent incident
    assert!(!manager.resolve_incident("nonexistent").unwrap());
    
    // Try to get non-existent incident
    assert!(manager.get_incident("nonexistent").unwrap().is_none());
}

#[test]
fn test_incident_with_runbooks() {
    let mut runbooks = HashMap::new();
    runbooks.insert("database_error".to_string(), "https://wiki.example.com/database-runbook".to_string());
    
    let config = IncidentResponseConfig {
        auto_create_tickets: true,
        notification_channels: vec!["slack".to_string()],
        escalation_policy: "standard".to_string(),
        runbooks,
    };
    
    let manager = IncidentManager::new(config);
    
    let incident_id = manager.create_incident(
        "Database Error",
        "Database returned error code 500",
        "medium"
    ).unwrap();
    
    let incidents = manager.get_active_incidents().unwrap();
    assert_eq!(incidents.len(), 1);
    
    // Resolve the incident
    assert!(manager.resolve_incident(&incident_id).unwrap());
}