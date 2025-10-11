//! Data protection and compliance module
//!
//! This module provides functionality for ensuring compliance with data protection regulations
//! such as GDPR, CCPA, and other privacy laws.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

/// Data classification levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DataClassification {
    Public,
    Internal,
    Confidential,
    Restricted,
    HighlyRestricted,
}

/// Data subject rights
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DataSubjectRight {
    RightToAccess,
    RightToRectification,
    RightToErasure,
    RightToRestrictProcessing,
    RightToDataPortability,
    RightToObject,
    RightsRelatedToAutomatedDecisionMaking,
}

/// Personal data record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalDataRecord {
    pub id: String,
    pub subject_id: String,
    pub data_categories: Vec<String>,
    pub purposes: Vec<String>,
    pub legal_basis: Vec<String>,
    pub retention_period: u64, // in days
    pub classification: DataClassification,
    pub created_at: u64,
    pub updated_at: u64,
    pub deleted_at: Option<u64>,
}

/// Consent record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsentRecord {
    pub id: String,
    pub subject_id: String,
    pub purpose: String,
    pub granted: bool,
    pub timestamp: u64,
    pub expiration: Option<u64>,
    pub metadata: HashMap<String, String>,
}

/// Data processing activity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataProcessingActivity {
    pub id: String,
    pub name: String,
    pub description: String,
    pub data_categories: Vec<String>,
    pub purposes: Vec<String>,
    pub legal_basis: Vec<String>,
    pub data_sources: Vec<String>,
    pub data_recipients: Vec<String>,
    pub retention_policies: HashMap<String, u64>,
    pub security_measures: Vec<String>,
    pub responsible_parties: Vec<String>,
}

/// Data protection impact assessment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DPIA {
    pub id: String,
    pub activity_id: String,
    pub assessment_date: u64,
    pub assessor: String,
    pub risks: Vec<String>,
    pub mitigations: Vec<String>,
    pub residual_risks: Vec<String>,
    pub approval_status: String,
    pub approval_date: Option<u64>,
    pub next_review_date: Option<u64>,
}

/// Compliance manager
pub struct ComplianceManager {
    personal_data_records: HashMap<String, PersonalDataRecord>,
    consent_records: HashMap<String, ConsentRecord>,
    processing_activities: HashMap<String, DataProcessingActivity>,
    dpia_records: HashMap<String, DPIA>,
    data_subject_rights: HashMap<DataSubjectRight, bool>,
    retention_policies: HashMap<String, u64>,
}

impl ComplianceManager {
    /// Create a new compliance manager
    pub fn new() -> Self {
        Self {
            personal_data_records: HashMap::new(),
            consent_records: HashMap::new(),
            processing_activities: HashMap::new(),
            dpia_records: HashMap::new(),
            data_subject_rights: HashMap::new(),
            retention_policies: HashMap::new(),
        }
    }
    
    /// Register personal data processing
    pub fn register_personal_data(
        &mut self,
        subject_id: &str,
        data_categories: Vec<String>,
        purposes: Vec<String>,
        legal_basis: Vec<String>,
        retention_period: u64,
        classification: DataClassification,
    ) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_secs();
            
        let record = PersonalDataRecord {
            id: id.clone(),
            subject_id: subject_id.to_string(),
            data_categories,
            purposes,
            legal_basis,
            retention_period,
            classification,
            created_at: timestamp,
            updated_at: timestamp,
            deleted_at: None,
        };
        
        self.personal_data_records.insert(id.clone(), record);
        id
    }
    
    /// Record consent
    pub fn record_consent(
        &mut self,
        subject_id: &str,
        purpose: &str,
        granted: bool,
        expiration: Option<u64>,
        metadata: HashMap<String, String>,
    ) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_secs();
            
        let consent = ConsentRecord {
            id: id.clone(),
            subject_id: subject_id.to_string(),
            purpose: purpose.to_string(),
            granted,
            timestamp,
            expiration,
            metadata,
        };
        
        self.consent_records.insert(id.clone(), consent);
        id
    }
    
    /// Check if consent is valid for a purpose
    pub fn is_consent_valid(&self, subject_id: &str, purpose: &str) -> bool {
        self.consent_records.values().any(|consent| {
            consent.subject_id == subject_id &&
            consent.purpose == purpose &&
            consent.granted &&
            consent.expiration.map(|exp| exp > current_timestamp()).unwrap_or(true)
        })
    }
    
    /// Register data processing activity
    pub fn register_processing_activity(&mut self, activity: DataProcessingActivity) -> String {
        let id = activity.id.clone();
        self.processing_activities.insert(id.clone(), activity);
        id
    }
    
    /// Conduct DPIA
    pub fn conduct_dpia(&mut self, dpia: DPIA) -> String {
        let id = dpia.id.clone();
        self.dpia_records.insert(id.clone(), dpia);
        id
    }
    
    /// Get personal data records for a subject
    pub fn get_subject_data(&self, subject_id: &str) -> Vec<&PersonalDataRecord> {
        self.personal_data_records
            .values()
            .filter(|record| record.subject_id == subject_id && record.deleted_at.is_none())
            .collect()
    }
    
    /// Delete personal data (right to erasure)
    pub fn delete_subject_data(&mut self, subject_id: &str) -> usize {
        let timestamp = current_timestamp();
        let mut deleted_count = 0;
        
        for record in self.personal_data_records.values_mut() {
            if record.subject_id == subject_id && record.deleted_at.is_none() {
                record.deleted_at = Some(timestamp);
                deleted_count += 1;
            }
        }
        
        deleted_count
    }
    
    /// Export personal data (right to data portability)
    pub fn export_subject_data(&self, subject_id: &str) -> Vec<&PersonalDataRecord> {
        self.get_subject_data(subject_id)
    }
    
    /// Set retention policy for data category
    pub fn set_retention_policy(&mut self, category: &str, days: u64) {
        self.retention_policies.insert(category.to_string(), days);
    }
    
    /// Apply retention policies and delete expired data
    pub fn apply_retention_policies(&mut self) -> usize {
        let timestamp = current_timestamp();
        let mut deleted_count = 0;
        
        for record in self.personal_data_records.values_mut() {
            if record.deleted_at.is_none() {
                let record_age = timestamp - record.created_at;
                let max_retention = record.retention_period;
                
                if record_age > max_retention * 24 * 60 * 60 {
                    record.deleted_at = Some(timestamp);
                    deleted_count += 1;
                }
            }
        }
        
        deleted_count
    }
    
    /// Check if data processing is compliant
    pub fn is_processing_compliant(&self, activity_id: &str) -> bool {
        if let Some(activity) = self.processing_activities.get(activity_id) {
            // Check if there's a DPIA for high-risk processing
            let has_dpia = self.dpia_records.values().any(|dpia| {
                dpia.activity_id == activity_id && dpia.approval_status == "approved"
            });
            
            // For this example, we'll consider processing compliant if:
            // 1. It has legal basis
            // 2. If it's high-risk, it has an approved DPIA
            !activity.legal_basis.is_empty() && 
            (activity.data_categories.len() < 5 || has_dpia)
        } else {
            false
        }
    }
}

/// Get current timestamp
fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs()
}

/// Data breach notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataBreach {
    pub id: String,
    pub timestamp: u64,
    pub description: String,
    pub affected_records: usize,
    pub affected_subjects: Vec<String>,
    pub severity: String, // low, medium, high, critical
    pub reported_to_authorities: bool,
    pub reported_to_subjects: bool,
    pub mitigation_steps: Vec<String>,
    pub status: String, // detected, reported, mitigated, closed
}

/// Breach notification manager
pub struct BreachNotificationManager {
    breaches: HashMap<String, DataBreach>,
}

impl BreachNotificationManager {
    pub fn new() -> Self {
        Self {
            breaches: HashMap::new(),
        }
    }
    
    /// Report a data breach
    pub fn report_breach(
        &mut self,
        description: &str,
        affected_records: usize,
        affected_subjects: Vec<String>,
        severity: &str,
    ) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        let timestamp = current_timestamp();
        
        let breach = DataBreach {
            id: id.clone(),
            timestamp,
            description: description.to_string(),
            affected_records,
            affected_subjects,
            severity: severity.to_string(),
            reported_to_authorities: false,
            reported_to_subjects: false,
            mitigation_steps: Vec::new(),
            status: "detected".to_string(),
        };
        
        self.breaches.insert(id.clone(), breach);
        id
    }
    
    /// Mark breach as reported to authorities
    pub fn mark_reported_to_authorities(&mut self, breach_id: &str) {
        if let Some(breach) = self.breaches.get_mut(breach_id) {
            breach.reported_to_authorities = true;
            if breach.reported_to_subjects {
                breach.status = "reported".to_string();
            }
        }
    }
    
    /// Mark breach as reported to subjects
    pub fn mark_reported_to_subjects(&mut self, breach_id: &str) {
        if let Some(breach) = self.breaches.get_mut(breach_id) {
            breach.reported_to_subjects = true;
            if breach.reported_to_authorities {
                breach.status = "reported".to_string();
            }
        }
    }
    
    /// Add mitigation step
    pub fn add_mitigation_step(&mut self, breach_id: &str, step: &str) {
        if let Some(breach) = self.breaches.get_mut(breach_id) {
            breach.mitigation_steps.push(step.to_string());
        }
    }
    
    /// Close breach
    pub fn close_breach(&mut self, breach_id: &str) {
        if let Some(breach) = self.breaches.get_mut(breach_id) {
            breach.status = "closed".to_string();
        }
    }
    
    /// Get breaches that need authority notification (within 72 hours)
    pub fn get_breaches_needing_authority_notification(&self) -> Vec<&DataBreach> {
        let now = current_timestamp();
        let notification_deadline = 72 * 60 * 60; // 72 hours in seconds
        
        self.breaches.values().filter(|breach| {
            !breach.reported_to_authorities && 
            (now - breach.timestamp) < notification_deadline &&
            breach.severity != "low"
        }).collect()
    }
}

/// Compliance reporting
pub struct ComplianceReporter {
    compliance_manager: ComplianceManager,
    breach_manager: BreachNotificationManager,
}

impl ComplianceReporter {
    pub fn new(compliance_manager: ComplianceManager, breach_manager: BreachNotificationManager) -> Self {
        Self {
            compliance_manager,
            breach_manager,
        }
    }
    
    /// Generate compliance summary report
    pub fn generate_compliance_summary(&self) -> serde_json::Value {
        serde_json::json!({
            "total_personal_data_records": self.compliance_manager.personal_data_records.len(),
            "total_consent_records": self.compliance_manager.consent_records.len(),
            "total_processing_activities": self.compliance_manager.processing_activities.len(),
            "total_dpias": self.compliance_manager.dpia_records.len(),
            "total_breaches": self.breach_manager.breaches.len(),
            "breaches_needing_notification": self.breach_manager.get_breaches_needing_authority_notification().len(),
            "timestamp": current_timestamp()
        })
    }
    
    /// Generate data subject report
    pub fn generate_subject_report(&self, subject_id: &str) -> serde_json::Value {
        let data_records = self.compliance_manager.get_subject_data(subject_id);
        let consent_records: Vec<&ConsentRecord> = self.compliance_manager.consent_records
            .values()
            .filter(|consent| consent.subject_id == subject_id)
            .collect();
            
        serde_json::json!({
            "subject_id": subject_id,
            "personal_data_records": data_records.len(),
            "consent_records": consent_records.len(),
            "data_categories": data_records.iter().flat_map(|r| r.data_categories.clone()).collect::<HashSet<_>>(),
            "purposes": data_records.iter().flat_map(|r| r.purposes.clone()).collect::<HashSet<_>>(),
            "timestamp": current_timestamp()
        })
    }
}