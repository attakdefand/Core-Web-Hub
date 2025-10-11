//! Performance monitoring dashboards

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::info;

/// Dashboard panel type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PanelType {
    Graph,
    Gauge,
    Table,
    Log,
}

/// Dashboard panel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardPanel {
    pub id: String,
    pub title: String,
    pub panel_type: PanelType,
    pub datasource: String,
    pub query: String,
    pub options: HashMap<String, serde_json::Value>,
}

/// Dashboard configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dashboard {
    pub id: String,
    pub name: String,
    pub description: String,
    pub panels: Vec<DashboardPanel>,
    pub refresh_interval: std::time::Duration,
}

/// Dashboard manager for creating and managing dashboards
pub struct DashboardManager {
    dashboards: Arc<RwLock<HashMap<String, Dashboard>>>,
}

impl DashboardManager {
    /// Create a new dashboard manager
    pub fn new() -> Self {
        Self {
            dashboards: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Add a new dashboard
    pub fn add_dashboard(&self, dashboard: Dashboard) -> Result<(), String> {
        let name = dashboard.name.clone();
        let mut dashboards = self.dashboards.write().map_err(|_| "Failed to acquire write lock")?;
        dashboards.insert(dashboard.id.clone(), dashboard);
        info!("Added dashboard: {}", name);
        Ok(())
    }

    /// Remove a dashboard
    pub fn remove_dashboard(&self, dashboard_id: &str) -> Result<bool, String> {
        let mut dashboards = self.dashboards.write().map_err(|_| "Failed to acquire write lock")?;
        let removed = dashboards.remove(dashboard_id).is_some();
        if removed {
            info!("Removed dashboard: {}", dashboard_id);
        }
        Ok(removed)
    }

    /// Get a dashboard by ID
    pub fn get_dashboard(&self, dashboard_id: &str) -> Result<Option<Dashboard>, String> {
        let dashboards = self.dashboards.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(dashboards.get(dashboard_id).cloned())
    }

    /// Get all dashboards
    pub fn get_all_dashboards(&self) -> Result<Vec<Dashboard>, String> {
        let dashboards = self.dashboards.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(dashboards.values().cloned().collect())
    }

    /// Update a dashboard
    pub fn update_dashboard(&self, dashboard: Dashboard) -> Result<bool, String> {
        let name = dashboard.name.clone();
        let mut dashboards = self.dashboards.write().map_err(|_| "Failed to acquire write lock")?;
        let updated = dashboards.contains_key(&dashboard.id);
        dashboards.insert(dashboard.id.clone(), dashboard);
        if updated {
            info!("Updated dashboard: {}", name);
        }
        Ok(updated)
    }

    /// Generate HTML for a dashboard
    pub fn generate_dashboard_html(&self, dashboard_id: &str) -> Result<String, String> {
        let dashboard = self.get_dashboard(dashboard_id)?
            .ok_or_else(|| format!("Dashboard not found: {}", dashboard_id))?;

        let mut html = r#"<!DOCTYPE html>
<html>
<head>
    <title>"#.to_string();
        
        html.push_str(&dashboard.name);
        html.push_str(r#"</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; background-color: #f5f5f5; }
        .dashboard { max-width: 1200px; margin: 0 auto; }
        .header { text-align: center; margin-bottom: 30px; }
        .panels { display: grid; grid-template-columns: repeat(auto-fit, minmax(500px, 1fr)); gap: 20px; }
        .panel { background: white; border-radius: 8px; padding: 20px; box-shadow: 0 2px 4px rgba(0,0,0,0.1); }
        .panel-title { font-size: 18px; font-weight: bold; margin-bottom: 15px; color: #333; }
        .graph { height: 300px; background: #f8f9fa; border: 1px solid #e9ecef; border-radius: 4px; display: flex; align-items: center; justify-content: center; }
        .gauge { height: 200px; background: #f8f9fa; border: 1px solid #e9ecef; border-radius: 4px; display: flex; align-items: center; justify-content: center; }
        .table { background: #f8f9fa; border: 1px solid #e9ecef; border-radius: 4px; padding: 10px; }
        .log { height: 300px; background: #f8f9fa; border: 1px solid #e9ecef; border-radius: 4px; padding: 10px; overflow-y: auto; font-family: monospace; }
    </style>
</head>
<body>
    <div class="dashboard">
        <div class="header">
            <h1>"#);
        
        html.push_str(&dashboard.name);
        html.push_str(r#"</h1>
            <p>"#);
        html.push_str(&dashboard.description);
        html.push_str(r#"</p>
        </div>
        <div class="panels">"#);

        for panel in &dashboard.panels {
            html.push_str(r#"<div class="panel">
                <div class="panel-title">"#);
            html.push_str(&panel.title);
            html.push_str(r#"</div>"#);
            
            match panel.panel_type {
                PanelType::Graph => {
                    html.push_str(r#"<div class="graph">
                        <div>Graph visualization for: "#);
                    html.push_str(&panel.query);
                    html.push_str(r#"</div>
                    </div>"#);
                }
                PanelType::Gauge => {
                    html.push_str(r#"<div class="gauge">
                        <div>Gauge visualization for: "#);
                    html.push_str(&panel.query);
                    html.push_str(r#"</div>
                    </div>"#);
                }
                PanelType::Table => {
                    html.push_str(r#"<div class="table">
                        <div>Table visualization for: "#);
                    html.push_str(&panel.query);
                    html.push_str(r#"</div>
                    </div>"#);
                }
                PanelType::Log => {
                    html.push_str(r#"<div class="log">
                        <div>Log visualization for: "#);
                    html.push_str(&panel.query);
                    html.push_str(r#"</div>
                    </div>"#);
                }
            }
            
            html.push_str(r#"</div>"#);
        }

        html.push_str(r#"</div>
    </div>
</body>
</html>"#);

        Ok(html)
    }

    /// Generate JSON data for a dashboard panel
    pub fn generate_panel_data(&self, dashboard_id: &str, panel_id: &str) -> Result<serde_json::Value, String> {
        let dashboard = self.get_dashboard(dashboard_id)?
            .ok_or_else(|| format!("Dashboard not found: {}", dashboard_id))?;
            
        let panel = dashboard.panels.iter()
            .find(|p| p.id == panel_id)
            .ok_or_else(|| format!("Panel not found: {}", panel_id))?;

        // In a real implementation, this would query the actual datasource
        // For now, we'll return mock data based on the panel type
        let data = match panel.panel_type {
            PanelType::Graph => {
                serde_json::json!({
                    "type": "timeseries",
                    "data": [
                        {"time": "2023-01-01T00:00:00Z", "value": 10},
                        {"time": "2023-01-01T01:00:00Z", "value": 15},
                        {"time": "2023-01-01T02:00:00Z", "value": 12},
                        {"time": "2023-01-01T03:00:00Z", "value": 18},
                        {"time": "2023-01-01T04:00:00Z", "value": 20}
                    ]
                })
            }
            PanelType::Gauge => {
                serde_json::json!({
                    "type": "gauge",
                    "value": 75,
                    "min": 0,
                    "max": 100,
                    "label": "CPU Usage %"
                })
            }
            PanelType::Table => {
                serde_json::json!({
                    "type": "table",
                    "columns": ["Name", "Value", "Status"],
                    "rows": [
                        ["Service A", "99.9%", "Healthy"],
                        ["Service B", "98.5%", "Warning"],
                        ["Service C", "99.2%", "Healthy"]
                    ]
                })
            }
            PanelType::Log => {
                serde_json::json!({
                    "type": "logs",
                    "entries": [
                        {"timestamp": "2023-01-01T00:00:00Z", "level": "INFO", "message": "Service started"},
                        {"timestamp": "2023-01-01T00:01:00Z", "level": "INFO", "message": "Processing requests"},
                        {"timestamp": "2023-01-01T00:02:00Z", "level": "WARN", "message": "High memory usage"},
                        {"timestamp": "2023-01-01T00:03:00Z", "level": "ERROR", "message": "Connection timeout"}
                    ]
                })
            }
        };

        Ok(data)
    }
}

impl Default for DashboardManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Incident response configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentResponseConfig {
    pub auto_create_tickets: bool,
    pub notification_channels: Vec<String>,
    pub escalation_policy: String,
    pub runbooks: HashMap<String, String>, // Error pattern -> Runbook URL
}

/// Incident manager for automated incident response
pub struct IncidentManager {
    config: IncidentResponseConfig,
    active_incidents: Arc<RwLock<HashMap<String, Incident>>>,
}

/// Incident record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Incident {
    pub id: String,
    pub title: String,
    pub description: String,
    pub severity: String,
    pub status: String, // active, acknowledged, resolved
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub acknowledged_at: Option<chrono::DateTime<chrono::Utc>>,
    pub resolved_at: Option<chrono::DateTime<chrono::Utc>>,
    pub assignee: Option<String>,
    pub related_alerts: Vec<String>,
}

impl IncidentManager {
    /// Create a new incident manager
    pub fn new(config: IncidentResponseConfig) -> Self {
        Self {
            config,
            active_incidents: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new incident
    pub fn create_incident(&self, title: &str, description: &str, severity: &str) -> Result<String, String> {
        let incident_id = format!("INC-{}", chrono::Utc::now().timestamp());
        
        let incident = Incident {
            id: incident_id.clone(),
            title: title.to_string(),
            description: description.to_string(),
            severity: severity.to_string(),
            status: "active".to_string(),
            created_at: chrono::Utc::now(),
            acknowledged_at: None,
            resolved_at: None,
            assignee: None,
            related_alerts: Vec::new(),
        };
        
        let mut incidents = self.active_incidents.write().map_err(|_| "Failed to acquire write lock")?;
        incidents.insert(incident_id.clone(), incident);
        
        info!("Created incident: {}", incident_id);
        
        // In a real implementation, we would:
        // 1. Create tickets in issue tracking system
        // 2. Send notifications to appropriate channels
        // 3. Trigger escalation policy if needed
        
        Ok(incident_id)
    }

    /// Acknowledge an incident
    pub fn acknowledge_incident(&self, incident_id: &str, assignee: &str) -> Result<bool, String> {
        let mut incidents = self.active_incidents.write().map_err(|_| "Failed to acquire write lock")?;
        if let Some(incident) = incidents.get_mut(incident_id) {
            incident.status = "acknowledged".to_string();
            incident.acknowledged_at = Some(chrono::Utc::now());
            incident.assignee = Some(assignee.to_string());
            info!("Acknowledged incident: {} assigned to {}", incident_id, assignee);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Resolve an incident
    pub fn resolve_incident(&self, incident_id: &str) -> Result<bool, String> {
        let mut incidents = self.active_incidents.write().map_err(|_| "Failed to acquire write lock")?;
        if let Some(incident) = incidents.get_mut(incident_id) {
            incident.status = "resolved".to_string();
            incident.resolved_at = Some(chrono::Utc::now());
            info!("Resolved incident: {}", incident_id);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Get all active incidents
    pub fn get_active_incidents(&self) -> Result<Vec<Incident>, String> {
        let incidents = self.active_incidents.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(incidents.values()
            .filter(|incident| incident.status == "active" || incident.status == "acknowledged")
            .cloned()
            .collect())
    }

    /// Get incident by ID
    pub fn get_incident(&self, incident_id: &str) -> Result<Option<Incident>, String> {
        let incidents = self.active_incidents.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(incidents.get(incident_id).cloned())
    }
}

impl Default for IncidentManager {
    fn default() -> Self {
        Self::new(IncidentResponseConfig {
            auto_create_tickets: true,
            notification_channels: vec!["slack".to_string(), "email".to_string()],
            escalation_policy: "standard".to_string(),
            runbooks: HashMap::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dashboard_manager_creation() {
        let manager = DashboardManager::new();
        assert!(manager.get_all_dashboards().unwrap().is_empty());
    }

    #[test]
    fn test_add_and_get_dashboard() {
        let manager = DashboardManager::new();
        let dashboard = Dashboard {
            id: "test-dashboard".to_string(),
            name: "Test Dashboard".to_string(),
            description: "A test dashboard".to_string(),
            panels: vec![],
            refresh_interval: std::time::Duration::from_secs(30),
        };

        assert!(manager.add_dashboard(dashboard).is_ok());
        assert_eq!(manager.get_all_dashboards().unwrap().len(), 1);
        
        let retrieved = manager.get_dashboard("test-dashboard").unwrap().unwrap();
        assert_eq!(retrieved.name, "Test Dashboard");
    }

    #[test]
    fn test_generate_dashboard_html() {
        let manager = DashboardManager::new();
        let panel = DashboardPanel {
            id: "test-panel".to_string(),
            title: "Test Panel".to_string(),
            panel_type: PanelType::Graph,
            datasource: "prometheus".to_string(),
            query: "rate(http_requests_total[5m])".to_string(),
            options: HashMap::new(),
        };
        
        let dashboard = Dashboard {
            id: "test-dashboard".to_string(),
            name: "Test Dashboard".to_string(),
            description: "A test dashboard".to_string(),
            panels: vec![panel],
            refresh_interval: std::time::Duration::from_secs(30),
        };

        assert!(manager.add_dashboard(dashboard).is_ok());
        let html = manager.generate_dashboard_html("test-dashboard").unwrap();
        assert!(html.contains("<title>Test Dashboard</title>"));
        assert!(html.contains("<div class=\"panel-title\">Test Panel</div>"));
    }

    #[test]
    fn test_incident_manager() {
        let manager = IncidentManager::new(IncidentResponseConfig {
            auto_create_tickets: true,
            notification_channels: vec!["slack".to_string()],
            escalation_policy: "standard".to_string(),
            runbooks: HashMap::new(),
        });

        let incident_id = manager.create_incident("Test Incident", "This is a test incident", "high").unwrap();
        assert!(!incident_id.is_empty());

        let incidents = manager.get_active_incidents().unwrap();
        assert_eq!(incidents.len(), 1);
        assert_eq!(incidents[0].title, "Test Incident");

        assert!(manager.acknowledge_incident(&incident_id, "test-user").unwrap());
        assert!(manager.resolve_incident(&incident_id).unwrap());

        let incidents = manager.get_active_incidents().unwrap();
        assert_eq!(incidents.len(), 0);
    }
}