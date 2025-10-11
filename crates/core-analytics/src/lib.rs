//! Core Analytics Crate
//!
//! This crate provides advanced analytics and reporting capabilities for the core-web platform.
//! It builds upon the existing ClickHouse integration and adds comprehensive reporting,
//! dashboarding, and data visualization features.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use tracing::{info, instrument};
use std::collections::HashMap;

/// Analytics data point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPoint {
    /// Timestamp of the data point
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Metric name
    pub metric: String,
    /// Metric value
    pub value: f64,
    /// Tags associated with this data point
    pub tags: HashMap<String, String>,
}

/// Report configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    /// Report name
    pub name: String,
    /// Report description
    pub description: String,
    /// Metrics to include in the report
    pub metrics: Vec<String>,
    /// Time range for the report
    pub time_range: TimeRange,
    /// Report format
    pub format: ReportFormat,
    /// Schedule for automated report generation
    pub schedule: Option<ReportSchedule>,
}

/// Time range for analytics queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    /// Start time
    pub start: chrono::DateTime<chrono::Utc>,
    /// End time
    pub end: chrono::DateTime<chrono::Utc>,
}

/// Report format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReportFormat {
    Json,
    Csv,
    Html,
    Pdf,
}

/// Report schedule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSchedule {
    /// Cron expression for scheduling
    pub cron_expression: String,
    /// Recipients for the report
    pub recipients: Vec<String>,
}

/// Analytics report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticsReport {
    /// Report ID
    pub id: String,
    /// Report configuration
    pub config: ReportConfig,
    /// Generated data
    pub data: Vec<DataPoint>,
    /// Generated at timestamp
    pub generated_at: chrono::DateTime<chrono::Utc>,
    /// Report status
    pub status: ReportStatus,
}

/// Report status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ReportStatus {
    Pending,
    Generating,
    Completed,
    Failed,
}

/// Dashboard configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardConfig {
    /// Dashboard name
    pub name: String,
    /// Dashboard description
    pub description: String,
    /// Panels to display
    pub panels: Vec<DashboardPanel>,
    /// Refresh interval in seconds
    pub refresh_interval: u64,
    /// Access controls
    pub access_controls: Vec<String>,
}

/// Dashboard panel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardPanel {
    /// Panel ID
    pub id: String,
    /// Panel title
    pub title: String,
    /// Panel type
    pub panel_type: PanelType,
    /// Data source
    pub datasource: String,
    /// Query to execute
    pub query: String,
    /// Visualization options
    pub options: HashMap<String, serde_json::Value>,
}

/// Panel types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PanelType {
    Graph,
    Gauge,
    Table,
    Heatmap,
    PieChart,
}

/// Analytics manager for handling reports and dashboards
pub struct AnalyticsManager {
    /// ClickHouse client
    _clickhouse_client: clickhouse::Client,
    /// Reports storage
    reports: HashMap<String, AnalyticsReport>,
    /// Dashboards storage
    dashboards: HashMap<String, DashboardConfig>,
}

impl std::fmt::Debug for AnalyticsManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AnalyticsManager")
            .field("reports", &self.reports)
            .field("dashboards", &self.dashboards)
            .finish()
    }
}

impl AnalyticsManager {
    /// Create a new analytics manager
    pub fn new(clickhouse_url: &str) -> Self {
        let client = clickhouse::Client::default()
            .with_url(clickhouse_url);
        
        Self {
            _clickhouse_client: client,
            reports: HashMap::new(),
            dashboards: HashMap::new(),
        }
    }
    
    /// Create a new report
    #[instrument]
    pub fn create_report(&mut self, config: ReportConfig) -> Result<String> {
        info!("Creating new report: {}", config.name);
        
        let report_id = uuid::Uuid::new_v4().to_string();
        
        let report = AnalyticsReport {
            id: report_id.clone(),
            config,
            data: Vec::new(),
            generated_at: chrono::Utc::now(),
            status: ReportStatus::Pending,
        };
        
        self.reports.insert(report_id.clone(), report);
        Ok(report_id)
    }
    
    /// Generate a report
    #[instrument]
    pub async fn generate_report(&mut self, report_id: &str) -> Result<()> {
        info!("Generating report: {}", report_id);
        
        if let Some(report) = self.reports.get_mut(report_id) {
            report.status = ReportStatus::Generating;
            
            // In a real implementation, this would:
            // 1. Connect to ClickHouse
            // 2. Execute queries for the configured metrics
            // 3. Collect and process the data
            // 4. Store the results in the report
            
            // Mock data for demonstration
            let mock_data = vec![
                DataPoint {
                    timestamp: chrono::Utc::now(),
                    metric: "requests_per_second".to_string(),
                    value: 1250.0,
                    tags: HashMap::new(),
                },
                DataPoint {
                    timestamp: chrono::Utc::now(),
                    metric: "error_rate".to_string(),
                    value: 0.02,
                    tags: HashMap::new(),
                }
            ];
            
            report.data = mock_data;
            report.generated_at = chrono::Utc::now();
            report.status = ReportStatus::Completed;
            
            Ok(())
        } else {
            Err(anyhow::anyhow!("Report not found"))
        }
    }
    
    /// Get a report
    #[instrument]
    pub fn get_report(&self, report_id: &str) -> Option<&AnalyticsReport> {
        self.reports.get(report_id)
    }
    
    /// List all reports
    #[instrument]
    pub fn list_reports(&self) -> Vec<&AnalyticsReport> {
        self.reports.values().collect()
    }
    
    /// Create a new dashboard
    #[instrument]
    pub fn create_dashboard(&mut self, config: DashboardConfig) -> Result<String> {
        info!("Creating new dashboard: {}", config.name);
        
        let dashboard_id = uuid::Uuid::new_v4().to_string();
        self.dashboards.insert(dashboard_id.clone(), config);
        Ok(dashboard_id)
    }
    
    /// Get a dashboard
    #[instrument]
    pub fn get_dashboard(&self, dashboard_id: &str) -> Option<&DashboardConfig> {
        self.dashboards.get(dashboard_id)
    }
    
    /// List all dashboards
    #[instrument]
    pub fn list_dashboards(&self) -> Vec<&DashboardConfig> {
        self.dashboards.values().collect()
    }
    
    /// Execute a query and return results
    #[instrument]
    pub async fn execute_query(&self, query: &str) -> Result<Vec<serde_json::Value>> {
        info!("Executing analytics query: {}", query);
        
        // In a real implementation, this would:
        // 1. Execute the query against ClickHouse
        // 2. Parse the results
        // 3. Return the data
        
        // Mock implementation for demonstration
        let mock_results = vec![
            serde_json::json!({
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "metric": "mock_metric",
                "value": 42.0
            })
        ];
        
        Ok(mock_results)
    }
    
    /// Generate dashboard HTML
    #[instrument]
    pub fn generate_dashboard_html(&self, dashboard_id: &str) -> Result<String> {
        if let Some(dashboard) = self.dashboards.get(dashboard_id) {
            info!("Generating HTML for dashboard: {}", dashboard.name);
            
            // In a real implementation, this would:
            // 1. Execute queries for each panel
            // 2. Generate appropriate visualizations
            // 3. Create a complete HTML page
            
            let html = format!(
                r#"<!DOCTYPE html>
<html>
<head>
    <title>{}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 20px; }}
        .dashboard {{ max-width: 1200px; margin: 0 auto; }}
        .panel {{ border: 1px solid #ddd; border-radius: 4px; padding: 15px; margin-bottom: 20px; }}
        .panel-title {{ font-size: 18px; font-weight: bold; margin-bottom: 10px; }}
        .visualization {{ height: 300px; background-color: #f5f5f5; display: flex; align-items: center; justify-content: center; }}
    </style>
</head>
<body>
    <div class="dashboard">
        <h1>{}</h1>
        <p>{}</p>
        {}
    </div>
</body>
</html>"#,
                dashboard.name,
                dashboard.name,
                dashboard.description,
                dashboard.panels.iter().map(|panel| {
                    format!(
                        r#"<div class="panel">
    <div class="panel-title">{}</div>
    <div class="visualization">{} visualization for: {}</div>
</div>"#,
                        panel.title,
                        match panel.panel_type {
                            PanelType::Graph => "Graph",
                            PanelType::Gauge => "Gauge",
                            PanelType::Table => "Table",
                            PanelType::Heatmap => "Heatmap",
                            PanelType::PieChart => "Pie Chart",
                        },
                        panel.query
                    )
                }).collect::<Vec<String>>().join("\n")
            );
            
            Ok(html)
        } else {
            Err(anyhow::anyhow!("Dashboard not found"))
        }
    }
}

/// Data aggregation functions
pub struct DataAggregator;

impl DataAggregator {
    /// Calculate average value
    pub fn calculate_average(data: &[DataPoint]) -> f64 {
        if data.is_empty() {
            0.0
        } else {
            data.iter().map(|dp| dp.value).sum::<f64>() / data.len() as f64
        }
    }
    
    /// Calculate sum
    pub fn calculate_sum(data: &[DataPoint]) -> f64 {
        data.iter().map(|dp| dp.value).sum()
    }
    
    /// Calculate min value
    pub fn calculate_min(data: &[DataPoint]) -> f64 {
        data.iter().map(|dp| dp.value).fold(f64::INFINITY, f64::min)
    }
    
    /// Calculate max value
    pub fn calculate_max(data: &[DataPoint]) -> f64 {
        data.iter().map(|dp| dp.value).fold(f64::NEG_INFINITY, f64::max)
    }
    
    /// Calculate percentile
    pub fn calculate_percentile(data: &[DataPoint], percentile: f64) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        
        let mut sorted_values: Vec<f64> = data.iter().map(|dp| dp.value).collect();
        sorted_values.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let index = (percentile / 100.0 * (sorted_values.len() - 1) as f64).round() as usize;
        sorted_values[index.min(sorted_values.len() - 1)]
    }
}

/// Export functionality for reports
pub struct ReportExporter;

impl ReportExporter {
    /// Export report to JSON
    pub fn export_to_json(report: &AnalyticsReport) -> Result<String> {
        serde_json::to_string_pretty(report)
            .map_err(|e| anyhow::anyhow!("Failed to serialize report: {}", e))
    }
    
    /// Export report to CSV
    pub fn export_to_csv(report: &AnalyticsReport) -> Result<String> {
        let mut csv = String::new();
        
        // Header
        csv.push_str("timestamp,metric,value,tags\n");
        
        // Data rows
        for data_point in &report.data {
            csv.push_str(&format!(
                "{},{},{:.1},\"{}\"\n",
                data_point.timestamp.to_rfc3339(),
                data_point.metric,
                data_point.value,
                serde_json::to_string(&data_point.tags).unwrap_or_default()
            ));
        }
        
        Ok(csv)
    }
    
    /// Export report to HTML
    pub fn export_to_html(report: &AnalyticsReport) -> Result<String> {
        let html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <title>Analytics Report: {}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 20px; }}
        table {{ border-collapse: collapse; width: 100%; }}
        th, td {{ border: 1px solid #ddd; padding: 8px; text-align: left; }}
        th {{ background-color: #f2f2f2; }}
    </style>
</head>
<body>
    <h1>Analytics Report: {}</h1>
    <p>Generated at: {}</p>
    <p>Status: {:?}</p>
    <table>
        <thead>
            <tr>
                <th>Timestamp</th>
                <th>Metric</th>
                <th>Value</th>
                <th>Tags</th>
            </tr>
        </thead>
        <tbody>
            {}
        </tbody>
    </table>
</body>
</html>"#,
            report.config.name,
            report.config.name,
            report.generated_at.to_rfc3339(),
            report.status,
            report.data.iter().map(|dp| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td>{:.1}</td><td>{}</td></tr>",
                    dp.timestamp.to_rfc3339(),
                    dp.metric,
                    dp.value,
                    serde_json::to_string(&dp.tags).unwrap_or_default()
                )
            }).collect::<Vec<String>>().join("\n")
        );
        
        Ok(html)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analytics_manager_creation() {
        let manager = AnalyticsManager::new("http://localhost:8123");
        assert!(manager.list_reports().is_empty());
        assert!(manager.list_dashboards().is_empty());
    }

    #[test]
    fn test_report_creation() {
        let mut manager = AnalyticsManager::new("http://localhost:8123");
        
        let config = ReportConfig {
            name: "Test Report".to_string(),
            description: "A test report".to_string(),
            metrics: vec!["requests_per_second".to_string(), "error_rate".to_string()],
            time_range: TimeRange {
                start: chrono::Utc::now() - chrono::Duration::hours(24),
                end: chrono::Utc::now(),
            },
            format: ReportFormat::Json,
            schedule: None,
        };
        
        let report_id = manager.create_report(config).unwrap();
        assert!(!report_id.is_empty());
        
        let report = manager.get_report(&report_id).unwrap();
        assert_eq!(report.config.name, "Test Report");
        assert_eq!(report.status, ReportStatus::Pending);
    }

    #[test]
    fn test_dashboard_creation() {
        let mut manager = AnalyticsManager::new("http://localhost:8123");
        
        let panel = DashboardPanel {
            id: "test-panel".to_string(),
            title: "Test Panel".to_string(),
            panel_type: PanelType::Graph,
            datasource: "clickhouse".to_string(),
            query: "SELECT * FROM metrics".to_string(),
            options: HashMap::new(),
        };
        
        let config = DashboardConfig {
            name: "Test Dashboard".to_string(),
            description: "A test dashboard".to_string(),
            panels: vec![panel],
            refresh_interval: 30,
            access_controls: vec!["admin".to_string()],
        };
        
        let dashboard_id = manager.create_dashboard(config).unwrap();
        assert!(!dashboard_id.is_empty());
        
        let dashboard = manager.get_dashboard(&dashboard_id).unwrap();
        assert_eq!(dashboard.name, "Test Dashboard");
        assert_eq!(dashboard.panels.len(), 1);
    }

    #[test]
    fn test_data_aggregation() {
        let data = vec![
            DataPoint {
                timestamp: chrono::Utc::now(),
                metric: "test".to_string(),
                value: 10.0,
                tags: HashMap::new(),
            },
            DataPoint {
                timestamp: chrono::Utc::now(),
                metric: "test".to_string(),
                value: 20.0,
                tags: HashMap::new(),
            },
            DataPoint {
                timestamp: chrono::Utc::now(),
                metric: "test".to_string(),
                value: 30.0,
                tags: HashMap::new(),
            },
        ];
        
        assert_eq!(DataAggregator::calculate_average(&data), 20.0);
        assert_eq!(DataAggregator::calculate_sum(&data), 60.0);
        assert_eq!(DataAggregator::calculate_min(&data), 10.0);
        assert_eq!(DataAggregator::calculate_max(&data), 30.0);
        assert_eq!(DataAggregator::calculate_percentile(&data, 50.0), 20.0);
    }

    #[test]
    fn test_report_export() {
        let report = AnalyticsReport {
            id: "test-report".to_string(),
            config: ReportConfig {
                name: "Test Report".to_string(),
                description: "A test report".to_string(),
                metrics: vec![],
                time_range: TimeRange {
                    start: chrono::Utc::now(),
                    end: chrono::Utc::now(),
                },
                format: ReportFormat::Json,
                schedule: None,
            },
            data: vec![],
            generated_at: chrono::Utc::now(),
            status: ReportStatus::Completed,
        };
        
        let json_result = ReportExporter::export_to_json(&report);
        assert!(json_result.is_ok());
        assert!(json_result.unwrap().contains("Test Report"));
        
        let csv_result = ReportExporter::export_to_csv(&report);
        assert!(csv_result.is_ok());
        assert!(csv_result.unwrap().contains("timestamp,metric,value,tags"));
        
        let html_result = ReportExporter::export_to_html(&report);
        assert!(html_result.is_ok());
        assert!(html_result.unwrap().contains("<title>Analytics Report: Test Report</title>"));
    }
}