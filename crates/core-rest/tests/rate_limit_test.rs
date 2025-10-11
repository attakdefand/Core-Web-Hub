#[cfg(test)]
mod tests {
    use core_rest::rate_limit::RateLimiter;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_rate_limiter_creation() {
        let limiter = RateLimiter::new(10, 60);
        assert!(true); // If we get here, the limiter was created successfully
    }

    #[test]
    fn test_rate_limiter_allow_request() {
        let limiter = RateLimiter::new(5, 60); // 5 requests per minute
        assert!(limiter.is_allowed("test_user"));
    }

    #[test]
    fn test_rate_limiter_block_excess_requests() {
        let limiter = RateLimiter::new(3, 60); // 3 requests per minute
        // Allow first 3 requests
        assert!(limiter.is_allowed("test_user"));
        assert!(limiter.is_allowed("test_user"));
        assert!(limiter.is_allowed("test_user"));
        // Block 4th request
        assert!(!limiter.is_allowed("test_user"));
    }

    #[test]
    fn test_rate_limiter_separate_users() {
        let limiter = RateLimiter::new(2, 60); // 2 requests per minute per user
        // User 1
        assert!(limiter.is_allowed("user1"));
        assert!(limiter.is_allowed("user1"));
        assert!(!limiter.is_allowed("user1"));
        // User 2 (separate limit)
        assert!(limiter.is_allowed("user2"));
        assert!(limiter.is_allowed("user2"));
        assert!(!limiter.is_allowed("user2"));
    }

    #[test]
    fn test_rate_limiter_window_reset() {
        let limiter = RateLimiter::new(2, 1); // 2 requests per second
        assert!(limiter.is_allowed("test_user"));
        assert!(limiter.is_allowed("test_user"));
        assert!(!limiter.is_allowed("test_user"));
        
        // Wait for window to reset
        thread::sleep(Duration::from_secs(2));
        
        // Should be allowed again
        assert!(limiter.is_allowed("test_user"));
    }

    #[test]
    fn test_rate_limiter_get_limit_info() {
        let limiter = RateLimiter::new(3, 60);
        assert!(limiter.is_allowed("test_user"));
        assert!(limiter.is_allowed("test_user"));
        
        let info = limiter.get_limit_info("test_user");
        assert!(info.is_some());
        let (count, remaining_time) = info.unwrap();
        assert_eq!(count, 2);
        assert!(remaining_time <= Duration::from_secs(60));
    }

    #[test]
    fn test_rate_limiter_no_info_for_unknown_user() {
        let limiter = RateLimiter::new(5, 60);
        let info = limiter.get_limit_info("unknown_user");
        assert!(info.is_none());
    }
}