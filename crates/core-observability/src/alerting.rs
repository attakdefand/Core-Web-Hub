//! Alerting system for monitoring and notifications

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{error, info, warn};
use std::fmt;

/// Alert severity levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertSeverity {
    Info,
    Warning,
    Critical,
    Fatal,
}

impl fmt::Display for AlertSeverity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// Alert status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertStatus {
    Active,
    Acknowledged,
    Resolved,
}

/// Alert definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub severity: AlertSeverity,
    pub condition: String, // In a real implementation, this would be a parsed expression
    pub threshold: f64,
    pub duration: std::time::Duration, // How long the condition must be true before alerting
    pub enabled: bool,
}

/// Active alert instance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: String,
    pub rule_id: String,
    pub name: String,
    pub severity: AlertSeverity,
    pub status: AlertStatus,
    pub message: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub labels: HashMap<String, String>,
}

/// Alert notification target
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationTarget {
    pub id: String,
    pub name: String,
    pub target_type: String, // email, slack, webhook, etc.
    pub config: HashMap<String, String>, // Configuration specific to the target type
}

/// Alert manager for handling alert rules and notifications
pub struct AlertManager {
    rules: Arc<RwLock<HashMap<String, AlertRule>>>,
    alerts: Arc<RwLock<HashMap<String, Alert>>>,
    targets: Arc<RwLock<HashMap<String, NotificationTarget>>>,
}

impl AlertManager {
    /// Create a new alert manager
    pub fn new() -> Self {
        Self {
            rules: Arc::new(RwLock::new(HashMap::new())),
            alerts: Arc::new(RwLock::new(HashMap::new())),
            targets: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Add a new alert rule
    pub fn add_rule(&self, rule: AlertRule) -> Result<(), String> {
        let mut rules = self.rules.write().map_err(|_| "Failed to acquire write lock")?;
        rules.insert(rule.id.clone(), rule);
        info!("Added alert rule");
        Ok(())
    }

    /// Remove an alert rule
    pub fn remove_rule(&self, rule_id: &str) -> Result<bool, String> {
        let mut rules = self.rules.write().map_err(|_| "Failed to acquire write lock")?;
        let removed = rules.remove(rule_id).is_some();
        if removed {
            info!("Removed alert rule: {}", rule_id);
        }
        Ok(removed)
    }

    /// Get all alert rules
    pub fn get_rules(&self) -> Result<Vec<AlertRule>, String> {
        let rules = self.rules.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(rules.values().cloned().collect())
    }

    /// Add a notification target
    pub fn add_notification_target(&self, target: NotificationTarget) -> Result<(), String> {
        let mut targets = self.targets.write().map_err(|_| "Failed to acquire write lock")?;
        targets.insert(target.id.clone(), target);
        info!("Added notification target");
        Ok(())
    }

    /// Remove a notification target
    pub fn remove_notification_target(&self, target_id: &str) -> Result<bool, String> {
        let mut targets = self.targets.write().map_err(|_| "Failed to acquire write lock")?;
        let removed = targets.remove(target_id).is_some();
        if removed {
            info!("Removed notification target: {}", target_id);
        }
        Ok(removed)
    }

    /// Evaluate alert rules and generate alerts
    pub fn evaluate_rules(&self, metric_name: &str, value: f64) -> Result<Vec<Alert>, String> {
        let rules = self.rules.read().map_err(|_| "Failed to acquire read lock")?;
        let mut triggered_alerts = Vec::new();

        for rule in rules.values() {
            if !rule.enabled {
                continue;
            }

            // Simple condition matching - in a real implementation, this would be more sophisticated
            if rule.condition == metric_name && value >= rule.threshold {
                let alert = Alert {
                    id: format!("{}-{}", rule.id, chrono::Utc::now().timestamp()),
                    rule_id: rule.id.clone(),
                    name: rule.name.clone(),
                    severity: rule.severity.clone(),
                    status: AlertStatus::Active,
                    message: format!("Alert triggered for {}: {} >= {}", metric_name, value, rule.threshold),
                    timestamp: chrono::Utc::now(),
                    labels: HashMap::new(),
                };

                triggered_alerts.push(alert);
            }
        }

        // Store the alerts
        if !triggered_alerts.is_empty() {
            let mut alerts = self.alerts.write().map_err(|_| "Failed to acquire write lock")?;
            for alert in &triggered_alerts {
                alerts.insert(alert.id.clone(), alert.clone());
                self.send_notifications(alert)?;
            }
        }

        Ok(triggered_alerts)
    }

    /// Send notifications for an alert
    fn send_notifications(&self, alert: &Alert) -> Result<(), String> {
        let targets = self.targets.read().map_err(|_| "Failed to acquire read lock")?;

        for target in targets.values() {
            match target.target_type.as_str() {
                "log" => {
                    // Log the alert
                    match alert.severity {
                        AlertSeverity::Info => info!("Alert: {}", alert.message),
                        AlertSeverity::Warning => warn!("Alert: {}", alert.message),
                        AlertSeverity::Critical => error!("Alert: {}", alert.message),
                        AlertSeverity::Fatal => error!("FATAL Alert: {}", alert.message),
                    }
                }
                "stdout" => {
                    // Print to stdout
                    println!("[{}] {}: {}", alert.severity, alert.name, alert.message);
                }
                _ => {
                    // In a real implementation, we would send to the actual target
                    warn!("Unsupported notification target type: {}", target.target_type);
                }
            }
        }

        Ok(())
    }

    /// Acknowledge an alert
    pub fn acknowledge_alert(&self, alert_id: &str) -> Result<bool, String> {
        let mut alerts = self.alerts.write().map_err(|_| "Failed to acquire write lock")?;
        if let Some(alert) = alerts.get_mut(alert_id) {
            alert.status = AlertStatus::Acknowledged;
            info!("Acknowledged alert: {}", alert_id);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Resolve an alert
    pub fn resolve_alert(&self, alert_id: &str) -> Result<bool, String> {
        let mut alerts = self.alerts.write().map_err(|_| "Failed to acquire write lock")?;
        if let Some(alert) = alerts.get_mut(alert_id) {
            alert.status = AlertStatus::Resolved;
            info!("Resolved alert: {}", alert_id);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Get all active alerts
    pub fn get_active_alerts(&self) -> Result<Vec<Alert>, String> {
        let alerts = self.alerts.read().map_err(|_| "Failed to acquire read lock")?;
        Ok(alerts.values()
            .filter(|alert| alert.status == AlertStatus::Active || alert.status == AlertStatus::Acknowledged)
            .cloned()
            .collect())
    }
}

impl Default for AlertManager {
    fn default() -> Self {
        Self::new()
    }
}

/// SLO (Service Level Objective) definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SLO {
    pub id: String,
    pub name: String,
    pub description: String,
    pub target: f64, // Target percentage (e.g., 99.9)
    pub window: std::time::Duration, // Time window for the SLO
    pub metric: String, // The metric to measure
    pub labels: HashMap<String, String>,
}

/// SLI (Service Level Indicator) measurement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SLI {
    pub slo_id: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub good_events: u64,
    pub total_events: u64,
    pub value: f64, // Calculated SLI value (good_events / total_events)
}

/// SLO manager for tracking service level objectives
pub struct SLOManager {
    slos: Arc<RwLock<HashMap<String, SLO>>>,
    sli_history: Arc<RwLock<HashMap<String, Vec<SLI>>>>,
}

impl SLOManager {
    /// Create a new SLO manager
    pub fn new() -> Self {
        Self {
            slos: Arc::new(RwLock::new(HashMap::new())),
            sli_history: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Add a new SLO
    pub fn add_slo(&self, slo: SLO) -> Result<(), String> {
        let name = slo.name.clone();
        let mut slos = self.slos.write().map_err(|_| "Failed to acquire write lock")?;
        slos.insert(slo.id.clone(), slo);
        info!("Added SLO: {}", name);
        Ok(())
    }

    /// Remove an SLO
    pub fn remove_slo(&self, slo_id: &str) -> Result<bool, String> {
        let mut slos = self.slos.write().map_err(|_| "Failed to acquire write lock")?;
        let removed = slos.remove(slo_id).is_some();
        if removed {
            info!("Removed SLO: {}", slo_id);
        }
        Ok(removed)
    }

    /// Record SLI measurement
    pub fn record_sli(&self, slo_id: &str, good_events: u64, total_events: u64) -> Result<(), String> {
        let slos = self.slos.read().map_err(|_| "Failed to acquire read lock")?;
        if !slos.contains_key(slo_id) {
            return Err(format!("SLO not found: {}", slo_id));
        }

        let sli = SLI {
            slo_id: slo_id.to_string(),
            timestamp: chrono::Utc::now(),
            good_events,
            total_events,
            value: if total_events > 0 {
                good_events as f64 / total_events as f64
            } else {
                1.0
            },
        };

        let mut history = self.sli_history.write().map_err(|_| "Failed to acquire write lock")?;
        let measurements = history.entry(slo_id.to_string()).or_insert_with(Vec::new);
        measurements.push(sli);

        // Keep only the last 100 measurements to prevent unbounded growth
        if measurements.len() > 100 {
            measurements.drain(0..measurements.len() - 100);
        }

        Ok(())
    }

    /// Get current SLI value for an SLO
    pub fn get_current_sli(&self, slo_id: &str) -> Result<Option<f64>, String> {
        let history = self.sli_history.read().map_err(|_| "Failed to acquire read lock")?;
        if let Some(measurements) = history.get(slo_id) {
            if let Some(latest) = measurements.last() {
                Ok(Some(latest.value))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }

    /// Check if an SLO is being violated
    pub fn is_slo_violated(&self, slo_id: &str) -> Result<Option<bool>, String> {
        let slos = self.slos.read().map_err(|_| "Failed to acquire read lock")?;
        if let Some(slo) = slos.get(slo_id) {
            if let Some(current_sli) = self.get_current_sli(slo_id)? {
                Ok(Some(current_sli < (slo.target / 100.0)))
            } else {
                Ok(None)
            }
        } else {
            Err(format!("SLO not found: {}", slo_id))
        }
    }
}

impl Default for SLOManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_manager_creation() {
        let manager = AlertManager::new();
        assert!(manager.get_rules().unwrap().is_empty());
        assert!(manager.get_active_alerts().unwrap().is_empty());
    }

    #[test]
    fn test_add_and_remove_rule() {
        let manager = AlertManager::new();
        let rule = AlertRule {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            severity: AlertSeverity::Warning,
            condition: "test_metric".to_string(),
            threshold: 100.0,
            duration: std::time::Duration::from_secs(60),
            enabled: true,
        };

        assert!(manager.add_rule(rule).is_ok());
        assert_eq!(manager.get_rules().unwrap().len(), 1);

        assert!(manager.remove_rule("test-rule").unwrap());
        assert_eq!(manager.get_rules().unwrap().len(), 0);
    }

    #[test]
    fn test_evaluate_rules() {
        let manager = AlertManager::new();
        let rule = AlertRule {
            id: "high_cpu".to_string(),
            name: "High CPU Usage".to_string(),
            description: "Alert when CPU usage is too high".to_string(),
            severity: AlertSeverity::Critical,
            condition: "cpu_usage".to_string(),
            threshold: 80.0,
            duration: std::time::Duration::from_secs(60),
            enabled: true,
        };

        assert!(manager.add_rule(rule).is_ok());

        // Test with a value below threshold
        let alerts = manager.evaluate_rules("cpu_usage", 75.0).unwrap();
        assert!(alerts.is_empty());

        // Test with a value above threshold
        let alerts = manager.evaluate_rules("cpu_usage", 85.0).unwrap();
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].severity, AlertSeverity::Critical);
        assert_eq!(alerts[0].status, AlertStatus::Active);
    }

    #[test]
    fn test_slo_manager() {
        let manager = SLOManager::new();
        let slo = SLO {
            id: "availability-slo".to_string(),
            name: "Service Availability".to_string(),
            description: "99.9% availability".to_string(),
            target: 99.9,
            window: std::time::Duration::from_secs(3600),
            metric: "http_request_success".to_string(),
            labels: HashMap::new(),
        };

        assert!(manager.add_slo(slo).is_ok());

        // Record some SLI measurements
        assert!(manager.record_sli("availability-slo", 999, 1000).is_ok());
        assert!(manager.record_sli("availability-slo", 998, 1000).is_ok());

        // Check current SLI
        let current_sli = manager.get_current_sli("availability-slo").unwrap().unwrap();
        assert_eq!(current_sli, 0.998);

        // Check SLO violation
        let is_violated = manager.is_slo_violated("availability-slo").unwrap().unwrap();
        assert!(is_violated); // 99.8% < 99.9% target
    }
}