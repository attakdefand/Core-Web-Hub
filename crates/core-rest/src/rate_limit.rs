use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct RateLimiter {
    limits: Mutex<HashMap<String, (usize, Instant)>>,
    max_requests: usize,
    window: Duration,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window_seconds: u64) -> Self {
        Self {
            limits: Mutex::new(HashMap::new()),
            max_requests,
            window: Duration::from_secs(window_seconds),
        }
    }

    pub fn is_allowed(&self, key: &str) -> bool {
        let mut limits = self.limits.lock().unwrap();
        let now = Instant::now();
        
        if let Some((count, last_request)) = limits.get_mut(key) {
            if now.duration_since(*last_request) > self.window {
                // Window has expired, reset count
                *count = 1;
                *last_request = now;
                true
            } else if *count < self.max_requests {
                // Within window and under limit
                *count += 1;
                true
            } else {
                // Rate limit exceeded
                false
            }
        } else {
            // First request for this key
            limits.insert(key.to_string(), (1, now));
            true
        }
    }

    pub fn get_limit_info(&self, key: &str) -> Option<(usize, Duration)> {
        let limits = self.limits.lock().unwrap();
        if let Some((count, last_request)) = limits.get(key) {
            let elapsed = last_request.elapsed();
            Some((*count, self.window.saturating_sub(elapsed)))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_rate_limiter_initial_request() {
        let limiter = RateLimiter::new(5, 60); // 5 requests per minute
        assert!(limiter.is_allowed("user1"));
    }

    #[test]
    fn test_rate_limiter_under_limit() {
        let limiter = RateLimiter::new(5, 60);
        for _ in 0..4 {
            assert!(limiter.is_allowed("user1"));
        }
    }

    #[test]
    fn test_rate_limiter_at_limit() {
        let limiter = RateLimiter::new(5, 60);
        for _ in 0..5 {
            assert!(limiter.is_allowed("user1"));
        }
        // 6th request should be denied
        assert!(!limiter.is_allowed("user1"));
    }

    #[test]
    fn test_rate_limiter_different_keys() {
        let limiter = RateLimiter::new(2, 60);
        assert!(limiter.is_allowed("user1"));
        assert!(limiter.is_allowed("user1"));
        assert!(!limiter.is_allowed("user1"));
        
        // Different user should have separate limit
        assert!(limiter.is_allowed("user2"));
        assert!(limiter.is_allowed("user2"));
        assert!(!limiter.is_allowed("user2"));
    }

    #[test]
    fn test_rate_limiter_window_expiration() {
        let limiter = RateLimiter::new(2, 1); // 2 requests per second
        assert!(limiter.is_allowed("user1"));
        assert!(limiter.is_allowed("user1"));
        assert!(!limiter.is_allowed("user1"));
        
        // Wait for window to expire
        thread::sleep(Duration::from_secs(2));
        
        // Should be allowed again
        assert!(limiter.is_allowed("user1"));
    }

    #[test]
    fn test_rate_limiter_get_limit_info() {
        let limiter = RateLimiter::new(3, 60);
        assert!(limiter.is_allowed("user1"));
        assert!(limiter.is_allowed("user1"));
        
        let info = limiter.get_limit_info("user1");
        assert!(info.is_some());
        let (count, remaining) = info.unwrap();
        assert_eq!(count, 2);
        assert!(remaining <= Duration::from_secs(60));
    }
}