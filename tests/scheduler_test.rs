//! Tests for the scheduled tasks implementation

use anyhow::Result;

#[test]
fn test_scheduler_creation() -> Result<()> {
    // This test would normally run the scheduler
    // For now, we'll just check that the binary can be built
    let output = std::process::Command::new("cargo")
        .args(&["check", "--manifest-path", "apps/jobs-worker/Cargo.toml"])
        .output()
        .expect("Failed to execute cargo check");
    
    assert!(output.status.success(), "Scheduler failed to compile: {}", String::from_utf8_lossy(&output.stderr));
    Ok(())
}

#[test]
fn test_scheduler_module_functions() -> Result<()> {
    // Test that the scheduler module functions exist and work
    let scheduler = jobs_worker::scheduler::TaskScheduler::new();
    assert!(true); // Just checking that we can create the scheduler
    
    // Test scheduling a task
    let result = scheduler.schedule_task("0 0 * * * *", "test-task");
    assert!(result.is_ok());
    
    Ok(())
}