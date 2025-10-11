use core_security::audit::{
    SecurityAuditManager, 
    Vulnerability, 
    VulnerabilitySeverity, 
    PenTestUtils, 
    VulnerabilityScanner,
    SecurityScanConfig,
    run_security_benchmarks
};

#[test]
fn test_security_audit_manager_creation() {
    let audit_manager = SecurityAuditManager::new();
    assert!(true); // If we get here, the manager was created successfully
}

#[test]
fn test_vulnerability_registration() {
    let mut audit_manager = SecurityAuditManager::new();
    
    let vulnerability = Vulnerability {
        id: "vuln_123".to_string(),
        name: "SQL Injection".to_string(),
        description: "Application is vulnerable to SQL injection attacks".to_string(),
        severity: VulnerabilitySeverity::High,
        cvss_score: Some(8.1),
        cve_id: Some("CVE-2023-12345".to_string()),
        affected_components: vec!["user_authentication".to_string()],
        remediation: "Use parameterized queries and input validation".to_string(),
        references: vec!["https://owasp.org/www-community/attacks/SQL_Injection".to_string()],
        detected_at: 1234567890,
        status: "new".to_string(),
    };
    
    let vuln_id = audit_manager.register_vulnerability(vulnerability);
    assert_eq!(vuln_id, "vuln_123");
    
    let retrieved_vuln = audit_manager.get_vulnerability("vuln_123");
    assert!(retrieved_vuln.is_some());
    assert_eq!(retrieved_vuln.unwrap().name, "SQL Injection");
}

#[test]
fn test_vulnerability_severity_filtering() {
    let mut audit_manager = SecurityAuditManager::new();
    
    // Add vulnerabilities of different severities
    let critical_vuln = Vulnerability {
        id: "vuln_critical".to_string(),
        name: "Remote Code Execution".to_string(),
        description: "Application allows remote code execution".to_string(),
        severity: VulnerabilitySeverity::Critical,
        cvss_score: Some(9.8),
        cve_id: Some("CVE-2023-54321".to_string()),
        affected_components: vec!["core_engine".to_string()],
        remediation: "Patch immediately and review all input handling".to_string(),
        references: vec![],
        detected_at: 1234567890,
        status: "new".to_string(),
    };
    
    let high_vuln = Vulnerability {
        id: "vuln_high".to_string(),
        name: "Broken Authentication".to_string(),
        description: "Authentication mechanisms can be bypassed".to_string(),
        severity: VulnerabilitySeverity::High,
        cvss_score: Some(8.1),
        cve_id: None,
        affected_components: vec!["auth_module".to_string()],
        remediation: "Implement proper authentication validation".to_string(),
        references: vec![],
        detected_at: 1234567890,
        status: "new".to_string(),
    };
    
    audit_manager.register_vulnerability(critical_vuln);
    audit_manager.register_vulnerability(high_vuln);
    
    // Filter by severity
    let critical_vulns = audit_manager.get_vulnerabilities_by_severity(&VulnerabilitySeverity::Critical);
    assert_eq!(critical_vulns.len(), 1);
    assert_eq!(critical_vulns[0].name, "Remote Code Execution");
    
    let high_vulns = audit_manager.get_vulnerabilities_by_severity(&VulnerabilitySeverity::High);
    assert_eq!(high_vulns.len(), 1);
    assert_eq!(high_vulns[0].name, "Broken Authentication");
}

#[test]
fn test_vulnerability_status_update() {
    let mut audit_manager = SecurityAuditManager::new();
    
    let vulnerability = Vulnerability {
        id: "vuln_123".to_string(),
        name: "Test Vulnerability".to_string(),
        description: "A test vulnerability".to_string(),
        severity: VulnerabilitySeverity::Medium,
        cvss_score: Some(5.0),
        cve_id: None,
        affected_components: vec!["test_component".to_string()],
        remediation: "Fix the issue".to_string(),
        references: vec![],
        detected_at: 1234567890,
        status: "new".to_string(),
    };
    
    audit_manager.register_vulnerability(vulnerability);
    
    // Update status
    let updated = audit_manager.update_vulnerability_status("vuln_123", "fixed");
    assert!(updated);
    
    let vuln = audit_manager.get_vulnerability("vuln_123").unwrap();
    assert_eq!(vuln.status, "fixed");
    
    // Try to update non-existent vulnerability
    let updated_nonexistent = audit_manager.update_vulnerability_status("nonexistent", "fixed");
    assert!(!updated_nonexistent);
}

#[test]
fn test_audit_report_generation() {
    let mut audit_manager = SecurityAuditManager::new();
    
    // Add some vulnerabilities
    let vuln1 = Vulnerability {
        id: "vuln_1".to_string(),
        name: "Critical Issue".to_string(),
        description: "A critical security issue".to_string(),
        severity: VulnerabilitySeverity::Critical,
        cvss_score: Some(9.0),
        cve_id: None,
        affected_components: vec!["component1".to_string()],
        remediation: "Fix immediately".to_string(),
        references: vec![],
        detected_at: 1234567890,
        status: "new".to_string(),
    };
    
    let vuln2 = Vulnerability {
        id: "vuln_2".to_string(),
        name: "High Issue".to_string(),
        description: "A high security issue".to_string(),
        severity: VulnerabilitySeverity::High,
        cvss_score: Some(7.0),
        cve_id: None,
        affected_components: vec!["component2".to_string()],
        remediation: "Fix soon".to_string(),
        references: vec![],
        detected_at: 1234567890,
        status: "new".to_string(),
    };
    
    audit_manager.register_vulnerability(vuln1);
    audit_manager.register_vulnerability(vuln2);
    
    // Generate report
    let report_id = audit_manager.generate_report("https://example.com", vec!["nmap".to_string(), "nikto".to_string()]);
    assert!(!report_id.is_empty());
    
    // Retrieve report
    let report = audit_manager.get_report(&report_id);
    assert!(report.is_some());
    
    let report = report.unwrap();
    assert_eq!(report.target, "https://example.com");
    assert_eq!(report.scan_tools, vec!["nmap".to_string(), "nikto".to_string()]);
    assert_eq!(report.vulnerabilities.len(), 2);
    
    // Check summary
    assert_eq!(report.summary.get("critical"), Some(&1));
    assert_eq!(report.summary.get("high"), Some(&1));
    assert_eq!(report.summary.get("medium"), Some(&0));
    assert_eq!(report.summary.get("low"), Some(&0));
    
    // Check recommendations
    assert!(!report.recommendations.is_empty());
    assert!(report.recommendations.iter().any(|r| r.contains("critical")));
}

#[test]
fn test_pen_test_utils() {
    // Test common vulnerability checking
    let vulnerabilities = PenTestUtils::check_common_vulnerabilities("http://example.com").unwrap();
    assert!(!vulnerabilities.is_empty());
    
    // Should find missing HTTPS vulnerability
    assert!(vulnerabilities.iter().any(|v| v.name == "Missing HTTPS"));
    
    // Should find missing security headers vulnerability
    assert!(vulnerabilities.iter().any(|v| v.name == "Missing Security Headers"));
    
    // Should find debug mode vulnerability
    assert!(vulnerabilities.iter().any(|v| v.name == "Debug Mode Enabled"));
}

#[test]
fn test_vulnerability_scanner() {
    let mut scanner = VulnerabilityScanner::new();
    
    let config = SecurityScanConfig {
        target_url: "http://example.com".to_string(),
        scan_tools: vec![], // Don't run external tools in tests
        exclude_patterns: vec![],
        timeout_seconds: 300,
        output_format: "json".to_string(),
    };
    
    // Run scan
    let result = scanner.scan("http://example.com", config);
    assert!(result.is_ok());
    
    let report_id = result.unwrap();
    assert!(!report_id.is_empty());
    
    // Check that vulnerabilities were found
    let audit_manager = scanner.audit_manager();
    let vulnerabilities = audit_manager.get_all_vulnerabilities();
    assert!(!vulnerabilities.is_empty());
}

#[test]
fn test_security_benchmarks() {
    let benchmarks = run_security_benchmarks();
    
    assert!(!benchmarks.is_empty());
    assert_eq!(benchmarks.len(), 4); // We defined 4 benchmarks
    
    // Check each benchmark
    let auth_benchmark = &benchmarks[0];
    assert_eq!(auth_benchmark.name, "Authentication Strength");
    assert!(auth_benchmark.passed);
    assert!(!auth_benchmark.recommendations.is_empty());
    
    let authz_benchmark = &benchmarks[1];
    assert_eq!(authz_benchmark.name, "Authorization Controls");
    assert!(authz_benchmark.passed);
    
    let data_benchmark = &benchmarks[2];
    assert_eq!(data_benchmark.name, "Data Protection");
    assert!(data_benchmark.passed);
    
    let network_benchmark = &benchmarks[3];
    assert_eq!(network_benchmark.name, "Network Security");
    assert!(network_benchmark.passed);
}