#[cfg(test)]
mod tests {
    use core_rest::idempotency::IdempotencyManager;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_idempotency_manager_creation() {
        let manager = IdempotencyManager::new();
        assert_eq!(manager.size(), 0);
    }

    #[test]
    fn test_store_response() {
        let manager = IdempotencyManager::new();
        let key = "test_key".to_string();
        let response = b"test response".to_vec();
        
        assert!(manager.store_response(key, response, 60));
    }

    #[test]
    fn test_get_response() {
        let manager = IdempotencyManager::new();
        let key = "test_key".to_string();
        let response = b"test response".to_vec();
        
        manager.store_response(key.clone(), response.clone(), 60);
        let retrieved = manager.get_response(&key);
        
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap(), response);
    }

    #[test]
    fn test_key_exists() {
        let manager = IdempotencyManager::new();
        let key = "test_key".to_string();
        let response = b"test response".to_vec();
        
        assert!(!manager.exists(&key));
        manager.store_response(key.clone(), response, 60);
        assert!(manager.exists(&key));
    }

    #[test]
    fn test_expired_response() {
        let manager = IdempotencyManager::new();
        let key = "test_key".to_string();
        let response = b"test response".to_vec();
        
        manager.store_response(key.clone(), response, 1); // 1 second TTL
        assert!(manager.exists(&key));
        
        // Wait for expiration
        thread::sleep(Duration::from_secs(2));
        
        assert!(!manager.exists(&key));
        assert!(manager.get_response(&key).is_none());
    }

    #[test]
    fn test_cleanup_expired_records() {
        let manager = IdempotencyManager::new();
        
        manager.store_response("key1".to_string(), b"response1".to_vec(), 1); // 1 second TTL
        manager.store_response("key2".to_string(), b"response2".to_vec(), 60); // 60 second TTL
        
        assert_eq!(manager.size(), 2);
        
        // Wait for first record to expire
        thread::sleep(Duration::from_secs(2));
        
        // Accessing any record should trigger cleanup
        let _ = manager.get_response("key2");
        
        // Only the non-expired record should remain
        assert_eq!(manager.size(), 1);
    }

    #[test]
    fn test_multiple_keys_isolation() {
        let manager = IdempotencyManager::new();
        
        manager.store_response("key1".to_string(), b"response1".to_vec(), 60);
        manager.store_response("key2".to_string(), b"response2".to_vec(), 60);
        
        let response1 = manager.get_response("key1");
        let response2 = manager.get_response("key2");
        
        assert_eq!(response1.unwrap(), b"response1");
        assert_eq!(response2.unwrap(), b"response2");
    }
}