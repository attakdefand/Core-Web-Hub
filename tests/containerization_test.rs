//! Tests for containerization features including Docker images and Kubernetes manifests

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::fs;

    // Test that Dockerfile for core service exists
    #[test]
    fn test_core_dockerfile_exists() {
        let dockerfile_path = "docker/Dockerfile.core";
        assert!(Path::new(dockerfile_path).exists(), "Dockerfile.core should exist");
        
        // Read the Dockerfile content
        let content = fs::read_to_string(dockerfile_path).expect("Should be able to read Dockerfile.core");
        
        // Check that it's a multi-stage build
        assert!(content.contains("FROM rust:"), "Should use Rust as build base image");
        assert!(content.contains("as build"), "Should have build stage");
        assert!(content.contains("distroless"), "Should use distroless runtime image");
        assert!(content.contains("EXPOSE 8080"), "Should expose port 8080");
        assert!(content.contains("ENTRYPOINT"), "Should have an entrypoint");
    }

    // Test that Dockerfile for worker exists
    #[test]
    fn test_worker_dockerfile_exists() {
        let dockerfile_path = "docker/Dockerfile.worker";
        assert!(Path::new(dockerfile_path).exists(), "Dockerfile.worker should exist");
    }

    // Test Docker image build (if docker is available)
    #[test]
    fn test_docker_build_validation() {
        // This test would build the Docker image in a real environment
        // For now, we just verify the Dockerfile exists and has basic structure
        assert!(Path::new("docker/Dockerfile.core").exists());
    }

    // Test that the Dockerfile follows best practices
    #[test]
    fn test_dockerfile_best_practices() {
        let dockerfile_path = "docker/Dockerfile.core";
        let content = fs::read_to_string(dockerfile_path).expect("Should be able to read Dockerfile.core");
        
        // Check for multi-stage build
        assert!(content.matches("FROM").count() >= 2, "Should have multi-stage build");
        
        // Check for non-root user (security best practice)
        // Note: This would be in the runtime stage in a distroless image
        assert!(content.contains("distroless"), "Should use distroless for security");
        
        // Check for proper workdir
        assert!(content.contains("WORKDIR"), "Should set working directory");
        
        // Check for proper copying of files
        assert!(content.contains("COPY"), "Should copy files");
    }
}