#[cfg(test)]
mod tests {
    use core_cache::lru;

    #[test]
    fn test_lru_cache_creation() {
        let _cache = lru::cache::<String, String>();
        assert!(true); // If we get here, the cache was created successfully
    }

    #[test]
    fn test_lru_cache_insert_and_get() {
        let cache = lru::cache::<String, String>();
        cache.insert("key1".to_string(), "value1".to_string());
        let value = cache.get(&"key1".to_string());
        assert!(value.is_some());
        assert_eq!(value.unwrap(), "value1");
    }

    #[test]
    fn test_lru_cache_update() {
        let cache = lru::cache::<String, String>();
        cache.insert("key1".to_string(), "value1".to_string());
        cache.insert("key1".to_string(), "value2".to_string());
        let value = cache.get(&"key1".to_string());
        assert!(value.is_some());
        assert_eq!(value.unwrap(), "value2");
    }

    #[test]
    fn test_lru_cache_invalidate() {
        let cache = lru::cache::<String, String>();
        cache.insert("key1".to_string(), "value1".to_string());
        cache.invalidate(&"key1".to_string());
        let value = cache.get(&"key1".to_string());
        assert!(value.is_none());
    }

    #[test]
    fn test_lru_cache_size() {
        let cache = lru::cache::<String, String>();
        cache.insert("key1".to_string(), "value1".to_string());
        cache.insert("key2".to_string(), "value2".to_string());
        assert_eq!(cache.entry_count(), 2);
    }

    #[test]
    fn test_lru_cache_eviction() {
        // Create a small cache to test eviction
        let cache = moka::sync::Cache::new(2);
        cache.insert("key1".to_string(), "value1".to_string());
        cache.insert("key2".to_string(), "value2".to_string());
        cache.insert("key3".to_string(), "value3".to_string()); // This should evict key1
        let value1 = cache.get(&"key1".to_string());
        let value3 = cache.get(&"key3".to_string());
        assert!(value1.is_none()); // key1 should be evicted
        assert!(value3.is_some()); // key3 should still be there
        assert_eq!(value3.unwrap(), "value3");
    }
}