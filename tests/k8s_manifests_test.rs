//! Tests for Kubernetes deployment manifests

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::fs;

    // Test that Kubernetes base directory exists
    #[test]
    fn test_k8s_base_directory_exists() {
        assert!(Path::new("k8s/base").exists(), "k8s/base directory should exist");
    }

    // Test that all required Kubernetes manifest files exist
    #[test]
    fn test_k8s_manifest_files_exist() {
        let required_files = vec![
            "k8s/base/configmap.yaml",
            "k8s/base/deployment.yaml",
            "k8s/base/ingress.yaml",
            "k8s/base/kustomization.yaml",
            "k8s/base/namespace.yaml",
            "k8s/base/secret.yaml",
            "k8s/base/service.yaml"
        ];
        
        for file_path in required_files {
            assert!(Path::new(file_path).exists(), "{} should exist", file_path);
        }
    }

    // Test deployment manifest structure
    #[test]
    fn test_deployment_manifest() {
        let manifest_path = "k8s/base/deployment.yaml";
        let content = fs::read_to_string(manifest_path).expect("Should be able to read deployment.yaml");
        
        // Check for required Kubernetes fields
        assert!(content.contains("apiVersion: apps/v1"), "Should have correct apiVersion");
        assert!(content.contains("kind: Deployment"), "Should be a Deployment");
        assert!(content.contains("metadata:"), "Should have metadata");
        assert!(content.contains("spec:"), "Should have spec");
        assert!(content.contains("template:"), "Should have template");
        
        // Check for container configuration
        assert!(content.contains("containers:"), "Should define containers");
        assert!(content.contains("image: core-web:latest"), "Should use core-web image");
        assert!(content.contains("ports:"), "Should define ports");
        assert!(content.contains("containerPort: 8080"), "Should expose port 8080");
        
        // Check for health checks
        assert!(content.contains("livenessProbe:"), "Should have liveness probe");
        assert!(content.contains("readinessProbe:"), "Should have readiness probe");
        assert!(content.contains("/healthz"), "Should use /healthz endpoint");
        assert!(content.contains("/readyz"), "Should use /readyz endpoint");
        
        // Check for security context
        assert!(content.contains("securityContext:"), "Should have security context");
        assert!(content.contains("runAsNonRoot: true"), "Should run as non-root");
    }

    // Test service manifest structure
    #[test]
    fn test_service_manifest() {
        let manifest_path = "k8s/base/service.yaml";
        let content = fs::read_to_string(manifest_path).expect("Should be able to read service.yaml");
        
        // Check for required Kubernetes fields
        assert!(content.contains("apiVersion: v1"), "Should have correct apiVersion");
        assert!(content.contains("kind: Service"), "Should be a Service");
        assert!(content.contains("metadata:"), "Should have metadata");
        assert!(content.contains("spec:"), "Should have spec");
        
        // Check for service configuration
        assert!(content.contains("selector:"), "Should have selector");
        assert!(content.contains("ports:"), "Should define ports");
        assert!(content.contains("targetPort: 8080"), "Should target port 8080");
    }

    // Test ingress manifest structure
    #[test]
    fn test_ingress_manifest() {
        let manifest_path = "k8s/base/ingress.yaml";
        let content = fs::read_to_string(manifest_path).expect("Should be able to read ingress.yaml");
        
        // Check for required Kubernetes fields
        assert!(content.contains("apiVersion:"), "Should have apiVersion");
        assert!(content.contains("kind: Ingress"), "Should be an Ingress");
        assert!(content.contains("metadata:"), "Should have metadata");
        assert!(content.contains("spec:"), "Should have spec");
    }

    // Test configmap manifest structure
    #[test]
    fn test_configmap_manifest() {
        let manifest_path = "k8s/base/configmap.yaml";
        let content = fs::read_to_string(manifest_path).expect("Should be able to read configmap.yaml");
        
        // Check for required Kubernetes fields
        assert!(content.contains("apiVersion: v1"), "Should have correct apiVersion");
        assert!(content.contains("kind: ConfigMap"), "Should be a ConfigMap");
        assert!(content.contains("metadata:"), "Should have metadata");
        assert!(content.contains("data:"), "Should have data section");
    }

    // Test secret manifest structure
    #[test]
    fn test_secret_manifest() {
        let manifest_path = "k8s/base/secret.yaml";
        let content = fs::read_to_string(manifest_path).expect("Should be able to read secret.yaml");
        
        // Check for required Kubernetes fields
        assert!(content.contains("apiVersion: v1"), "Should have correct apiVersion");
        assert!(content.contains("kind: Secret"), "Should be a Secret");
        assert!(content.contains("metadata:"), "Should have metadata");
        assert!(content.contains("data:"), "Should have data section");
    }

    // Test namespace manifest structure
    #[test]
    fn test_namespace_manifest() {
        let manifest_path = "k8s/base/namespace.yaml";
        let content = fs::read_to_string(manifest_path).expect("Should be able to read namespace.yaml");
        
        // Check for required Kubernetes fields
        assert!(content.contains("apiVersion: v1"), "Should have correct apiVersion");
        assert!(content.contains("kind: Namespace"), "Should be a Namespace");
        assert!(content.contains("metadata:"), "Should have metadata");
    }

    // Test kustomization file
    #[test]
    fn test_kustomization_file() {
        let manifest_path = "k8s/base/kustomization.yaml";
        let content = fs::read_to_string(manifest_path).expect("Should be able to read kustomization.yaml");
        
        // Check for required fields
        assert!(content.contains("resources:"), "Should list resources");
        assert!(content.contains("namespace:"), "Should define namespace");
    }

    // Test Kubernetes overlays structure
    #[test]
    fn test_k8s_overlays() {
        assert!(Path::new("k8s/overlays/dev").exists(), "k8s/overlays/dev should exist");
        assert!(Path::new("k8s/overlays/staging").exists(), "k8s/overlays/staging should exist");
        assert!(Path::new("k8s/overlays/prod").exists(), "k8s/overlays/prod should exist");
        
        // Check that each overlay has kustomization.yaml
        assert!(Path::new("k8s/overlays/dev/kustomization.yaml").exists(), 
                "k8s/overlays/dev/kustomization.yaml should exist");
        assert!(Path::new("k8s/overlays/staging/kustomization.yaml").exists(), 
                "k8s/overlays/staging/kustomization.yaml should exist");
        assert!(Path::new("k8s/overlays/prod/kustomization.yaml").exists(), 
                "k8s/overlays/prod/kustomization.yaml should exist");
    }
}