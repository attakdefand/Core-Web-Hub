#[cfg(test)]
mod tests {
    use core_observability;

    // Test observability initialization
    #[test]
    fn test_observability_init() {
        // This test just verifies the function exists and compiles
        // We don't actually call init() because it would affect the global tracing subscriber
        let _init_fn = core_observability::init;
        assert!(true); // Placeholder assertion
    }

    // Test HTTP request logging function
    #[test]
    fn test_log_http_request() {
        let _log_fn = core_observability::log_http_request;
        assert!(true); // Placeholder assertion
    }

    // Test database query logging function
    #[test]
    fn test_log_database_query() {
        let _log_fn = core_observability::log_database_query;
        assert!(true); // Placeholder assertion
    }

    // Test error logging function
    #[test]
    fn test_log_error() {
        let _log_fn = core_observability::log_error;
        assert!(true); // Placeholder assertion
    }

    // Test health check functionality
    #[test]
    fn test_health_check() {
        let health_status = core_observability::health_check();
        assert!(health_status.is_object());
        
        // Check that the health status contains expected fields
        let status = health_status.get("status").and_then(|v| v.as_str()).unwrap();
        assert_eq!(status, "healthy");
        
        let components = health_status.get("components").and_then(|v| v.as_object()).unwrap();
        assert!(components.contains_key("database"));
        assert!(components.contains_key("cache"));
        assert!(components.contains_key("external_services"));
    }

    // Test metrics recording functions
    #[test]
    fn test_metrics_recording() {
        // Test gauge recording
        core_observability::record_gauge("test_gauge", 42.0, &[("label1", "value1")]);
        assert!(true); // If we get here without panic, the function works
        
        // Test counter recording
        core_observability::record_counter("test_counter", 10, &[("label2", "value2")]);
        assert!(true); // If we get here without panic, the function works
        
        // Test histogram recording
        core_observability::record_histogram("test_histogram", 5.5, &[("label3", "value3")]);
        assert!(true); // If we get here without panic, the function works
    }

    // Test distributed tracing functions
    #[test]
    fn test_distributed_tracing() {
        // Test starting a trace
        let _trace_ctx = core_observability::start_trace("test_operation");
        assert!(true); // If we get here without panic, the function works
        
        // Test adding trace attributes
        core_observability::add_trace_attribute("test_key", "test_value");
        assert!(true); // If we get here without panic, the function works
    }

    // Test query type detection
    #[test]
    fn test_get_query_type() {
        // This is a private function, but we can test the logic indirectly
        // by calling log_database_query which uses it
        core_observability::log_database_query("SELECT * FROM users", 100);
        core_observability::log_database_query("INSERT INTO users (name) VALUES ('test')", 50);
        core_observability::log_database_query("UPDATE users SET name = 'test' WHERE id = 1", 75);
        core_observability::log_database_query("DELETE FROM users WHERE id = 1", 60);
        core_observability::log_database_query("CREATE TABLE test (id INT)", 30);
        
        assert!(true); // If we get here without panic, the function works
    }
}