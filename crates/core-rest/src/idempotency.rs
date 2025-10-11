use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct IdempotencyRecord {
    pub response: Vec<u8>,
    pub timestamp: Instant,
    pub ttl: Duration,
}

pub struct IdempotencyManager {
    records: Mutex<HashMap<String, IdempotencyRecord>>,
}

impl IdempotencyManager {
    pub fn new() -> Self {
        Self {
            records: Mutex::new(HashMap::new()),
        }
    }

    pub fn store_response(&self, key: String, response: Vec<u8>, ttl_seconds: u64) -> bool {
        let mut records = self.records.lock().unwrap();
        let record = IdempotencyRecord {
            response,
            timestamp: Instant::now(),
            ttl: Duration::from_secs(ttl_seconds),
        };
        
        records.insert(key, record);
        true
    }

    pub fn get_response(&self, key: &str) -> Option<Vec<u8>> {
        let mut records = self.records.lock().unwrap();
        
        // Clean up expired records first
        records.retain(|_, record| record.timestamp.elapsed() < record.ttl);
        
        if let Some(record) = records.get(key) {
            if record.timestamp.elapsed() < record.ttl {
                Some(record.response.clone())
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn exists(&self, key: &str) -> bool {
        let records = self.records.lock().unwrap();
        if let Some(record) = records.get(key) {
            record.timestamp.elapsed() < record.ttl
        } else {
            false
        }
    }

    pub fn size(&self) -> usize {
        let records = self.records.lock().unwrap();
        records.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_idempotency_manager_creation() {
        let manager = IdempotencyManager::new();
        assert_eq!(manager.size(), 0);
    }

    #[test]
    fn test_store_and_retrieve_response() {
        let manager = IdempotencyManager::new();
        let key = "test_key".to_string();
        let response = b"test response".to_vec();
        
        assert!(manager.store_response(key.clone(), response.clone(), 60));
        assert_eq!(manager.size(), 1);
        
        let retrieved = manager.get_response(&key);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap(), response);
    }

    #[test]
    fn test_idempotency_key_exists() {
        let manager = IdempotencyManager::new();
        let key = "test_key".to_string();
        let response = b"test response".to_vec();
        
        assert!(!manager.exists(&key));
        manager.store_response(key.clone(), response, 60);
        assert!(manager.exists(&key));
    }

    #[test]
    fn test_idempotency_expired_record() {
        let manager = IdempotencyManager::new();
        let key = "test_key".to_string();
        let response = b"test response".to_vec();
        
        manager.store_response(key.clone(), response, 1); // 1 second TTL
        assert!(manager.exists(&key));
        assert!(manager.get_response(&key).is_some());
        
        // Wait for expiration
        thread::sleep(Duration::from_secs(2));
        
        assert!(!manager.exists(&key));
        assert!(manager.get_response(&key).is_none());
        assert_eq!(manager.size(), 0); // Expired record should be cleaned up
    }

    #[test]
    fn test_multiple_keys() {
        let manager = IdempotencyManager::new();
        
        manager.store_response("key1".to_string(), b"response1".to_vec(), 60);
        manager.store_response("key2".to_string(), b"response2".to_vec(), 60);
        
        assert_eq!(manager.size(), 2);
        assert!(manager.exists("key1"));
        assert!(manager.exists("key2"));
        
        let response1 = manager.get_response("key1");
        let response2 = manager.get_response("key2");
        
        assert_eq!(response1.unwrap(), b"response1");
        assert_eq!(response2.unwrap(), b"response2");
    }
}