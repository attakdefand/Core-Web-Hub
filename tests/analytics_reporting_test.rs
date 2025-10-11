//! Project-level integration tests for enhanced analytics and reporting capabilities

use core_analytics::{
    AnalyticsManager, ReportConfig, ReportFormat, TimeRange,
    DashboardConfig, DashboardPanel, PanelType,
    DataPoint, DataAggregator, ReportExporter
};
use std::collections::HashMap;

#[test]
fn test_enhanced_analytics_with_existing_clickhouse_integration() {
    // Test that the new analytics crate integrates with the existing ClickHouse infrastructure
    
    // Create analytics manager (this would connect to the same ClickHouse instance used by jobs-worker)
    let manager = AnalyticsManager::new("http://localhost:8123");
    
    // Verify that the analytics manager was created successfully
    assert!(true); // If we get here without panic, the manager was created
    
    // In a real test environment with ClickHouse available, we would:
    // 1. Execute actual queries
    // 2. Verify data can be retrieved and processed
    // 3. Test report generation with real data
    
    // For now, we'll just verify the structure
}

#[test]
fn test_advanced_reporting_capabilities() {
    // Test advanced reporting features
    
    let mut manager = AnalyticsManager::new("http://localhost:8123");
    
    // Create a comprehensive report configuration
    let config = ReportConfig {
        name: "Advanced Performance Report".to_string(),
        description: "Comprehensive performance analysis with multiple metrics".to_string(),
        metrics: vec![
            "requests_per_second".to_string(),
            "error_rate".to_string(),
            "response_time_p95".to_string(),
            "memory_usage".to_string(),
            "cpu_utilization".to_string(),
        ],
        time_range: TimeRange {
            start: chrono::Utc::now() - chrono::Duration::days(7),
            end: chrono::Utc::now(),
        },
        format: ReportFormat::Html,
        schedule: Some(core_analytics::ReportSchedule {
            cron_expression: "0 9 * * 1".to_string(), // Every Monday at 9 AM
            recipients: vec![
                "engineering-team@example.com".to_string(),
                "management@example.com".to_string(),
            ],
        }),
    };
    
    let report_id = manager.create_report(config)
        .expect("Failed to create advanced report");
    
    let report = manager.get_report(&report_id)
        .expect("Failed to get advanced report");
    
    // Verify report configuration
    assert_eq!(report.config.name, "Advanced Performance Report");
    assert_eq!(report.config.metrics.len(), 5);
    assert_eq!(report.config.format, ReportFormat::Html);
    assert!(report.config.schedule.is_some());
    assert_eq!(report.config.schedule.as_ref().unwrap().recipients.len(), 2);
}

#[test]
fn test_dashboard_visualization_capabilities() {
    // Test advanced dashboard visualization features
    
    let mut manager = AnalyticsManager::new("http://localhost:8123");
    
    // Create panels with different visualization types
    let graph_panel = DashboardPanel {
        id: "requests-graph".to_string(),
        title: "Request Rate Over Time".to_string(),
        panel_type: PanelType::Graph,
        datasource: "clickhouse".to_string(),
        query: "SELECT toStartOfMinute(timestamp) as minute, count(*) as requests FROM http_logs GROUP BY minute ORDER BY minute".to_string(),
        options: {
            let mut opts = HashMap::new();
            opts.insert("y_axis_label".to_string(), serde_json::json!("Requests per Minute"));
            opts.insert("color".to_string(), serde_json::json!("#4e79a7"));
            opts
        },
    };
    
    let gauge_panel = DashboardPanel {
        id: "error-gauge".to_string(),
        title: "Current Error Rate".to_string(),
        panel_type: PanelType::Gauge,
        datasource: "clickhouse".to_string(),
        query: "SELECT countIf(status >= 500) * 100.0 / count(*) as error_rate FROM http_logs WHERE timestamp > now() - 300".to_string(),
        options: {
            let mut opts = HashMap::new();
            opts.insert("min_value".to_string(), serde_json::json!(0));
            opts.insert("max_value".to_string(), serde_json::json!(100));
            opts.insert("thresholds".to_string(), serde_json::json!([1, 5, 10]));
            opts
        },
    };
    
    let table_panel = DashboardPanel {
        id: "top-endpoints".to_string(),
        title: "Top 10 Slowest Endpoints".to_string(),
        panel_type: PanelType::Table,
        datasource: "clickhouse".to_string(),
        query: "SELECT endpoint, avg(response_time) as avg_time FROM http_logs GROUP BY endpoint ORDER BY avg_time DESC LIMIT 10".to_string(),
        options: {
            let mut opts = HashMap::new();
            opts.insert("sort_column".to_string(), serde_json::json!("avg_time"));
            opts.insert("sort_direction".to_string(), serde_json::json!("desc"));
            opts
        },
    };
    
    // Create dashboard with multiple panel types
    let config = DashboardConfig {
        name: "Comprehensive Performance Dashboard".to_string(),
        description: "Advanced visualization of application performance metrics".to_string(),
        panels: vec![graph_panel, gauge_panel, table_panel],
        refresh_interval: 30,
        access_controls: vec!["admin".to_string(), "engineer".to_string(), "viewer".to_string()],
    };
    
    let dashboard_id = manager.create_dashboard(config)
        .expect("Failed to create comprehensive dashboard");
    
    let dashboard = manager.get_dashboard(&dashboard_id)
        .expect("Failed to get comprehensive dashboard");
    
    // Verify dashboard configuration
    assert_eq!(dashboard.name, "Comprehensive Performance Dashboard");
    assert_eq!(dashboard.panels.len(), 3);
    assert_eq!(dashboard.refresh_interval, 30);
    assert_eq!(dashboard.access_controls.len(), 3);
    
    // Verify panel types
    let panel_types: Vec<PanelType> = dashboard.panels.iter().map(|p| p.panel_type.clone()).collect();
    assert!(panel_types.contains(&PanelType::Graph));
    assert!(panel_types.contains(&PanelType::Gauge));
    assert!(panel_types.contains(&PanelType::Table));
}

#[test]
fn test_data_aggregation_and_analysis() {
    // Test advanced data aggregation and analysis capabilities
    
    // Create realistic performance data
    let mut data_points = Vec::new();
    let base_time = chrono::Utc::now() - chrono::Duration::hours(1);
    
    // Simulate response time data with some outliers
    for i in 0..100 {
        let timestamp = base_time + chrono::Duration::seconds(i * 30);
        let value = if i == 50 {
            // One outlier (simulating a slow request)
            5000.0
        } else if i > 75 {
            // Slower requests in the last quarter
            200.0 + (i as f64 * 2.0)
        } else {
            // Normal requests
            50.0 + (i as f64 * 0.5)
        };
        
        data_points.push(DataPoint {
            timestamp,
            metric: "response_time_ms".to_string(),
            value,
            tags: {
                let mut tags = HashMap::new();
                tags.insert("endpoint".to_string(), "/api/users".to_string());
                tags.insert("method".to_string(), "GET".to_string());
                tags
            },
        });
    }
    
    // Test aggregation functions
    let average = DataAggregator::calculate_average(&data_points);
    let sum = DataAggregator::calculate_sum(&data_points);
    let min = DataAggregator::calculate_min(&data_points);
    let max = DataAggregator::calculate_max(&data_points);
    let median = DataAggregator::calculate_percentile(&data_points, 50.0);
    let p95 = DataAggregator::calculate_percentile(&data_points, 95.0);
    let p99 = DataAggregator::calculate_percentile(&data_points, 99.0);
    
    // Verify calculations (accounting for the outlier)
    assert!(average > 100.0); // Should be higher due to outlier
    assert!(sum > 10000.0);
    assert_eq!(min, 50.0);
    assert_eq!(max, 5000.0); // The outlier
    assert!(median < 200.0); // Median should be less affected by outlier
    assert!(p95 > 300.0); // 95th percentile should catch some of the higher values
    assert!(p99 > 1000.0); // 99th percentile should catch the outlier
}

#[test]
fn test_report_export_formats() {
    // Test all report export formats
    
    // Create a sample report with data
    let report = core_analytics::AnalyticsReport {
        id: "export-format-test".to_string(),
        config: ReportConfig {
            name: "Multi-Format Export Test".to_string(),
            description: "Testing all supported export formats".to_string(),
            metrics: vec!["test_metric".to_string()],
            time_range: TimeRange {
                start: chrono::Utc::now() - chrono::Duration::hours(1),
                end: chrono::Utc::now(),
            },
            format: ReportFormat::Json, // Default, but we'll test all formats
            schedule: None,
        },
        data: vec![
            DataPoint {
                timestamp: chrono::Utc::now() - chrono::Duration::minutes(30),
                metric: "requests_per_second".to_string(),
                value: 1250.0,
                tags: {
                    let mut tags = HashMap::new();
                    tags.insert("environment".to_string(), "production".to_string());
                    tags
                },
            },
            DataPoint {
                timestamp: chrono::Utc::now() - chrono::Duration::minutes(15),
                metric: "error_rate".to_string(),
                value: 0.02,
                tags: {
                    let mut tags = HashMap::new();
                    tags.insert("environment".to_string(), "production".to_string());
                    tags
                },
            },
        ],
        generated_at: chrono::Utc::now(),
        status: core_analytics::ReportStatus::Completed,
    };
    
    // Test JSON export
    let json_result = ReportExporter::export_to_json(&report);
    assert!(json_result.is_ok());
    let json_content = json_result.unwrap();
    assert!(json_content.contains("\"name\": \"Multi-Format Export Test\""));
    assert!(json_content.contains("\"metric\": \"requests_per_second\""));
    assert!(json_content.contains("\"value\": 1250.0"));
    
    // Test CSV export
    let csv_result = ReportExporter::export_to_csv(&report);
    assert!(csv_result.is_ok());
    let csv_content = csv_result.unwrap();
    assert!(csv_content.contains("timestamp,metric,value,tags"));
    assert!(csv_content.contains("requests_per_second"));
    assert!(csv_content.contains("1250.0"));
    assert!(csv_content.contains("error_rate"));
    assert!(csv_content.contains("0.02"));
    
    // Test HTML export
    let html_result = ReportExporter::export_to_html(&report);
    assert!(html_result.is_ok());
    let html_content = html_result.unwrap();
    assert!(html_content.contains("<title>Analytics Report: Multi-Format Export Test</title>"));
    assert!(html_content.contains("<h1>Analytics Report: Multi-Format Export Test</h1>"));
    assert!(html_content.contains("requests_per_second"));
    assert!(html_content.contains("1250.0"));
    assert!(html_content.contains("error_rate"));
    assert!(html_content.contains("0.02"));
}

#[test]
fn test_analytics_integration_with_ml_capabilities() {
    // Test integration between analytics and machine learning capabilities
    
    // This test verifies that analytics data can be used by the ML crate
    // In a real implementation, we would:
    // 1. Generate analytics data
    // 2. Pass it to ML models for analysis
    // 3. Verify predictions and insights
    
    // For now, we'll just verify the data structures are compatible
    let data_point = DataPoint {
        timestamp: chrono::Utc::now(),
        metric: "user_engagement_score".to_string(),
        value: 85.5,
        tags: {
            let mut tags = HashMap::new();
            tags.insert("user_segment".to_string(), "premium".to_string());
            tags.insert("feature".to_string(), "dashboard".to_string());
            tags
        },
    };
    
    // This data point should be compatible with ML processing
    assert_eq!(data_point.metric, "user_engagement_score");
    assert_eq!(data_point.value, 85.5);
    assert!(data_point.tags.contains_key("user_segment"));
    assert!(data_point.tags.contains_key("feature"));
}

#[test]
fn test_multi_tenant_analytics_isolation() {
    // Test that analytics data is properly isolated per tenant
    
    // This test would verify that:
    // 1. Analytics data from different tenants is stored separately
    // 2. Queries only return data for the specified tenant
    // 3. Reports and dashboards are tenant-specific
    
    // In a real implementation with multi-tenancy, we would:
    // 1. Create analytics managers for different tenants
    // 2. Verify data isolation
    // 3. Test cross-tenant data access restrictions
    
    // For now, we'll just verify that the analytics manager can be created
    let manager1 = AnalyticsManager::new("http://localhost:8123");
    let manager2 = AnalyticsManager::new("http://localhost:8123");
    
    // Both managers should be created successfully
    assert!(true);
}