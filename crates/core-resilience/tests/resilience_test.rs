#[cfg(test)]
mod tests {
    use core_resilience::retry;
    use core_resilience::timeout;
    use std::time::Duration;

    #[test]
    fn test_jitter_calculation() {
        let base = 100u64;
        let jittered = retry::jitter_ms(base);
        // The jittered value should be between base and base + base/2
        assert!(jittered >= base);
        assert!(jittered <= base + base/2);
    }

    #[test]
    fn test_exponential_backoff() {
        let initial_delay = 100u64;
        let multiplier = 2u64;
        
        let delay1 = retry::exponential_backoff(initial_delay, multiplier, 0);
        let delay2 = retry::exponential_backoff(initial_delay, multiplier, 1);
        let delay3 = retry::exponential_backoff(initial_delay, multiplier, 2);
        
        assert_eq!(delay1, initial_delay);
        assert_eq!(delay2, initial_delay * multiplier);
        assert_eq!(delay3, initial_delay * multiplier * multiplier);
    }

    #[test]
    fn test_retry_success_immediately() {
        let result = retry::retry(|| -> Result<String, &'static str> {
            Ok("success".to_string())
        }, 3, 100);
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "success");
    }

    #[test]
    fn test_retry_success_after_failures() {
        let mut attempts = 0;
        let result = retry::retry(|| -> Result<String, &'static str> {
            attempts += 1;
            if attempts < 3 {
                Err("temporary failure")
            } else {
                Ok("success".to_string())
            }
        }, 3, 100);
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "success");
        assert_eq!(attempts, 3);
    }

    #[tokio::test]
    async fn test_timeout_success() {
        let future = async {
            // A quick operation that should complete within the timeout
            "result"
        };
        
        let result = timeout::with_timeout(Duration::from_millis(1000), future).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "result");
    }

    #[tokio::test]
    async fn test_timeout_expiration() {
        let future = async {
            // A slow operation that should exceed the timeout
            tokio::time::sleep(Duration::from_millis(100)).await;
            "result"
        };
        
        let result = timeout::with_timeout(Duration::from_millis(10), future).await;
        assert!(result.is_err());
    }
}