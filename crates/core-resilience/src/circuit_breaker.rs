use std::sync::atomic::{AtomicUsize, AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

pub struct CircuitBreaker {
    failure_threshold: usize,
    timeout: Duration,
    failure_count: AtomicUsize,
    last_failure_time: std::sync::Mutex<Option<Instant>>,
    state: std::sync::Mutex<CircuitState>,
    half_open_request_allowed: AtomicBool,
}

impl CircuitBreaker {
    pub fn new(failure_threshold: usize, timeout: Duration) -> Self {
        Self {
            failure_threshold,
            timeout,
            failure_count: AtomicUsize::new(0),
            last_failure_time: std::sync::Mutex::new(None),
            state: std::sync::Mutex::new(CircuitState::Closed),
            half_open_request_allowed: AtomicBool::new(true),
        }
    }

    pub fn can_execute(&self) -> bool {
        let mut state = self.state.lock().unwrap();
        
        match *state {
            CircuitState::Closed => true,
            CircuitState::Open => {
                let last_failure = self.last_failure_time.lock().unwrap();
                if let Some(time) = *last_failure {
                    if time.elapsed() >= self.timeout {
                        // Transition to HalfOpen
                        *state = CircuitState::HalfOpen;
                        self.half_open_request_allowed.store(true, Ordering::Release);
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            CircuitState::HalfOpen => {
                // Only allow one request through in HalfOpen state
                self.half_open_request_allowed.compare_exchange(true, false, Ordering::Acquire, Ordering::Relaxed).is_ok()
            }
        }
    }

    pub fn on_success(&self) {
        // Reset failure count and set state to Closed
        self.failure_count.store(0, Ordering::Release);
        let mut state = self.state.lock().unwrap();
        *state = CircuitState::Closed;
    }

    pub fn on_failure(&self) {
        let failure_count = self.failure_count.fetch_add(1, Ordering::AcqRel) + 1;
        let mut last_failure_time = self.last_failure_time.lock().unwrap();
        *last_failure_time = Some(Instant::now());
        
        if failure_count >= self.failure_threshold {
            let mut state = self.state.lock().unwrap();
            *state = CircuitState::Open;
        }
    }

    pub fn get_state(&self) -> CircuitState {
        *self.state.lock().unwrap()
    }
    
    pub fn get_failure_count(&self) -> usize {
        self.failure_count.load(std::sync::atomic::Ordering::Relaxed)
    }
    
    #[cfg(test)]
    pub fn get_half_open_lock(&self) -> bool {
        self.half_open_request_allowed.load(std::sync::atomic::Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_circuit_breaker_initial_state() {
        let cb = CircuitBreaker::new(3, Duration::from_millis(100));
        assert_eq!(cb.get_state(), CircuitState::Closed);
        assert!(cb.can_execute());
    }

    #[test]
    fn test_circuit_breaker_failure_count() {
        let cb = CircuitBreaker::new(3, Duration::from_millis(100));
        
        cb.on_failure();
        cb.on_failure();
        assert_eq!(cb.get_state(), CircuitState::Closed);
        assert!(cb.can_execute());
        
        cb.on_failure();
        assert_eq!(cb.get_state(), CircuitState::Open);
        assert!(!cb.can_execute());
    }

    #[test]
    fn test_circuit_breaker_timeout() {
        let cb = CircuitBreaker::new(1, Duration::from_millis(100));
        cb.on_failure();
        assert_eq!(cb.get_state(), CircuitState::Open);
        assert!(!cb.can_execute());
        
        // Wait for timeout to expire
        thread::sleep(Duration::from_millis(150));
        
        // Should now be able to execute (HalfOpen state)
        assert!(cb.can_execute());
        assert_eq!(cb.get_state(), CircuitState::HalfOpen);
    }

    #[test]
    fn test_circuit_breaker_half_open_success() {
        let cb = CircuitBreaker::new(1, Duration::from_millis(100));
        cb.on_failure();
        assert_eq!(cb.get_state(), CircuitState::Open);
        
        // Wait for timeout to expire
        thread::sleep(Duration::from_millis(150));
        
        // State transition to HalfOpen only happens when can_execute() is called
        assert!(cb.can_execute());
        assert_eq!(cb.get_state(), CircuitState::HalfOpen);
        
        // Report success
        cb.on_success();
        
        // Should now be Closed
        assert_eq!(cb.get_state(), CircuitState::Closed);
        assert!(cb.can_execute());
    }
}