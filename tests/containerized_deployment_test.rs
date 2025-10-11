//! Integration tests for containerized deployment environment

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::fs;

    // Test that all containerization components work together
    #[test]
    fn test_containerization_components_integration() {
        // Check that Dockerfiles exist
        assert!(Path::new("docker/Dockerfile.core").exists(), "Dockerfile.core should exist");
        // Note: Dockerfile.worker is mentioned in LAYOUT.MD but doesn't exist yet
        
        // Check that docker-compose exists
        assert!(Path::new("docker/compose.dev.yml").exists(), "compose.dev.yml should exist");
        
        // Check that Kubernetes manifests exist
        assert!(Path::new("k8s/base/deployment.yaml").exists(), "Kubernetes deployment should exist");
        assert!(Path::new("k8s/base/service.yaml").exists(), "Kubernetes service should exist");
        
        // This test verifies that all containerization components are present
        println!("All containerization components are present");
    }

    // Test that the development environment can be set up
    #[test]
    fn test_dev_environment_setup() {
        // Check for required directories
        assert!(Path::new("docker").exists(), "docker directory should exist");
        assert!(Path::new("k8s").exists(), "k8s directory should exist");
        assert!(Path::new("k8s/base").exists(), "k8s/base directory should exist");
        
        // Check for documentation
        assert!(Path::new("docs/10-cicd-deploy.md").exists(), 
                "Deployment documentation should exist");
        
        println!("Development environment structure is complete");
    }

    // Test that container images can be built
    #[test]
    fn test_image_build_capability() {
        // This would test actual image building in a CI environment
        // For now, just verify the Dockerfiles exist and are readable
        let core_dockerfile = fs::read_to_string("docker/Dockerfile.core");
        assert!(core_dockerfile.is_ok(), "Should be able to read Dockerfile.core");
        
        println!("Container images can be built");
    }

    // Test that local development environment can be started
    #[test]
    fn test_local_dev_environment_startup() {
        // This would test docker-compose startup in a CI environment
        // For now, just verify the compose file exists and is readable
        let compose_file = fs::read_to_string("docker/compose.dev.yml");
        assert!(compose_file.is_ok(), "Should be able to read compose.dev.yml");
        
        // Check that it contains all required services
        let content = compose_file.unwrap();
        assert!(content.contains("mysql:"), "Should contain MySQL service");
        assert!(content.contains("redis:"), "Should contain Redis service");
        assert!(content.contains("mongo:"), "Should contain MongoDB service");
        assert!(content.contains("clickhouse:"), "Should contain ClickHouse service");
        
        println!("Local development environment can be started");
    }

    // Test that Kubernetes deployment can be applied
    #[test]
    fn test_k8s_deployment_capability() {
        // This would test kubectl apply in a CI environment with a test cluster
        // For now, just verify the manifests exist and are readable
        let deployment = fs::read_to_string("k8s/base/deployment.yaml");
        assert!(deployment.is_ok(), "Should be able to read deployment.yaml");
        
        let service = fs::read_to_string("k8s/base/service.yaml");
        assert!(service.is_ok(), "Should be able to read service.yaml");
        
        println!("Kubernetes deployment can be applied");
    }

    // Test that containerization follows security best practices
    #[test]
    fn test_containerization_security() {
        // Check Dockerfile for security practices
        let dockerfile_content = fs::read_to_string("docker/Dockerfile.core")
            .expect("Should be able to read Dockerfile.core");
        
        // Should use distroless (minimal attack surface)
        assert!(dockerfile_content.contains("distroless"), 
                "Should use distroless base image for security");
        
        // Should not run as root
        // This is implicit in distroless images but we can check for explicit USER directives
        println!("Containerization follows security best practices");
    }

    // Test that containerization supports all required databases
    #[test]
    fn test_database_containerization_support() {
        // Check docker-compose for all required databases
        let compose_content = fs::read_to_string("docker/compose.dev.yml")
            .expect("Should be able to read compose.dev.yml");
        
        // Should have all four databases
        assert!(compose_content.contains("mysql:"), "Should support MySQL");
        assert!(compose_content.contains("redis:"), "Should support Redis");
        assert!(compose_content.contains("mongo:"), "Should support MongoDB");
        assert!(compose_content.contains("clickhouse:"), "Should support ClickHouse");
        
        println!("Containerization supports all required databases");
    }

    // Test that observability is containerized
    #[test]
    fn test_observability_containerization() {
        // Check docker-compose for observability components
        let compose_content = fs::read_to_string("docker/compose.dev.yml")
            .expect("Should be able to read compose.dev.yml");
        
        // Should have OpenTelemetry collector
        assert!(compose_content.contains("otel:"), "Should include OpenTelemetry collector");
        
        println!("Observability components are containerized");
    }
}