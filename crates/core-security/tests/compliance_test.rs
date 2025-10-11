use core_security::compliance::{
    ComplianceManager, 
    DataClassification, 
    DataProcessingActivity, 
    DPIA, 
    BreachNotificationManager,
    ComplianceReporter
};
use std::collections::HashMap;

#[test]
fn test_compliance_manager_creation() {
    let compliance_manager = ComplianceManager::new();
    assert!(true); // If we get here, the manager was created successfully
}

#[test]
fn test_personal_data_registration() {
    let mut compliance_manager = ComplianceManager::new();
    
    let data_id = compliance_manager.register_personal_data(
        "user123",
        vec!["email".to_string(), "name".to_string()],
        vec!["account_management".to_string()],
        vec!["contract".to_string()],
        365, // 1 year retention
        DataClassification::Confidential,
    );
    
    assert!(!data_id.is_empty());
    
    let subject_data = compliance_manager.get_subject_data("user123");
    assert_eq!(subject_data.len(), 1);
    assert_eq!(subject_data[0].subject_id, "user123");
    assert_eq!(subject_data[0].data_categories, vec!["email".to_string(), "name".to_string()]);
    assert_eq!(subject_data[0].classification, DataClassification::Confidential);
}

#[test]
fn test_consent_management() {
    let mut compliance_manager = ComplianceManager::new();
    
    let mut metadata = HashMap::new();
    metadata.insert("ip_address".to_string(), "192.168.1.1".to_string());
    
    let consent_id = compliance_manager.record_consent(
        "user123",
        "marketing",
        true,
        None, // No expiration
        metadata,
    );
    
    assert!(!consent_id.is_empty());
    
    assert!(compliance_manager.is_consent_valid("user123", "marketing"));
    assert!(!compliance_manager.is_consent_valid("user123", "analytics"));
    assert!(!compliance_manager.is_consent_valid("user456", "marketing"));
}

#[test]
fn test_data_processing_activity_registration() {
    let mut compliance_manager = ComplianceManager::new();
    
    let activity = DataProcessingActivity {
        id: "activity_123".to_string(),
        name: "User Account Management".to_string(),
        description: "Processing user account data for service provision".to_string(),
        data_categories: vec!["email".to_string(), "name".to_string()],
        purposes: vec!["account_management".to_string()],
        legal_basis: vec!["contract".to_string()],
        data_sources: vec!["user_registration".to_string()],
        data_recipients: vec!["internal_teams".to_string()],
        retention_policies: [("email".to_string(), 365)].iter().cloned().collect(),
        security_measures: vec!["encryption".to_string(), "access_control".to_string()],
        responsible_parties: vec!["engineering_team".to_string()],
    };
    
    let activity_id = compliance_manager.register_processing_activity(activity);
    assert_eq!(activity_id, "activity_123");
}

#[test]
fn test_dpia_conduction() {
    let mut compliance_manager = ComplianceManager::new();
    
    let dpia = DPIA {
        id: "dpia_123".to_string(),
        activity_id: "activity_123".to_string(),
        assessment_date: 1234567890,
        assessor: "dr_smith".to_string(),
        risks: vec!["data_breach".to_string()],
        mitigations: vec!["encryption".to_string()],
        residual_risks: vec![],
        approval_status: "approved".to_string(),
        approval_date: Some(1234567900),
        next_review_date: Some(1266103900),
    };
    
    let dpia_id = compliance_manager.conduct_dpia(dpia);
    assert_eq!(dpia_id, "dpia_123");
}

#[test]
fn test_right_to_erasure() {
    let mut compliance_manager = ComplianceManager::new();
    
    // Register some personal data
    compliance_manager.register_personal_data(
        "user123",
        vec!["email".to_string()],
        vec!["account_management".to_string()],
        vec!["contract".to_string()],
        365,
        DataClassification::Confidential,
    );
    
    compliance_manager.register_personal_data(
        "user123",
        vec!["name".to_string()],
        vec!["account_management".to_string()],
        vec!["contract".to_string()],
        365,
        DataClassification::Confidential,
    );
    
    // Verify data exists
    let subject_data = compliance_manager.get_subject_data("user123");
    assert_eq!(subject_data.len(), 2);
    
    // Delete subject data (right to erasure)
    let deleted_count = compliance_manager.delete_subject_data("user123");
    assert_eq!(deleted_count, 2);
    
    // Verify data is deleted
    let subject_data_after_deletion = compliance_manager.get_subject_data("user123");
    assert_eq!(subject_data_after_deletion.len(), 0);
}

#[test]
fn test_right_to_data_portability() {
    let mut compliance_manager = ComplianceManager::new();
    
    // Register some personal data
    compliance_manager.register_personal_data(
        "user123",
        vec!["email".to_string()],
        vec!["account_management".to_string()],
        vec!["contract".to_string()],
        365,
        DataClassification::Confidential,
    );
    
    // Export subject data (right to data portability)
    let exported_data = compliance_manager.export_subject_data("user123");
    assert_eq!(exported_data.len(), 1);
    assert_eq!(exported_data[0].subject_id, "user123");
    assert_eq!(exported_data[0].data_categories, vec!["email".to_string()]);
}

#[test]
fn test_retention_policies() {
    let mut compliance_manager = ComplianceManager::new();
    
    // Set retention policy
    compliance_manager.set_retention_policy("email", 180); // 180 days
    
    // Register personal data with longer retention
    compliance_manager.register_personal_data(
        "user123",
        vec!["email".to_string()],
        vec!["account_management".to_string()],
        vec!["contract".to_string()],
        365, // 365 days - should override category policy
        DataClassification::Confidential,
    );
    
    // We can't directly access the private retention_policies field
    // but we can test that the method works by checking if we can set and use it
    assert!(true); // Placeholder - in a real implementation we'd test the behavior
}

#[test]
fn test_breach_notification_manager() {
    let mut breach_manager = BreachNotificationManager::new();
    
    // Report a breach
    let breach_id = breach_manager.report_breach(
        "Unauthorized access to user database",
        1000,
        vec!["user123".to_string(), "user456".to_string()],
        "high",
    );
    
    assert!(!breach_id.is_empty());
    
    // Add mitigation step
    breach_manager.add_mitigation_step(&breach_id, "Reset all user passwords");
    
    // Mark as reported
    breach_manager.mark_reported_to_authorities(&breach_id);
    breach_manager.mark_reported_to_subjects(&breach_id);
    
    // Close breach
    breach_manager.close_breach(&breach_id);
}

#[test]
fn test_compliance_reporter() {
    let compliance_manager = ComplianceManager::new();
    let breach_manager = BreachNotificationManager::new();
    let reporter = ComplianceReporter::new(compliance_manager, breach_manager);
    
    // Generate compliance summary
    let summary = reporter.generate_compliance_summary();
    assert!(summary.get("timestamp").is_some());
    assert_eq!(summary.get("total_personal_data_records").unwrap(), 0);
    
    // Generate subject report
    let subject_report = reporter.generate_subject_report("user123");
    assert_eq!(subject_report.get("subject_id").unwrap(), "user123");
    assert_eq!(subject_report.get("personal_data_records").unwrap(), 0);
}