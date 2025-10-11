use std::thread;
use std::time::Duration;

pub fn jitter_ms(base:u64)->u64{ base + fastrand::u64(..base/2) }

pub fn exponential_backoff(initial_delay: u64, multiplier: u64, attempt: u32) -> u64 {
    initial_delay * multiplier.pow(attempt)
}

pub fn retry<F, T, E>(mut operation: F, max_attempts: u32, initial_delay_ms: u64) -> Result<T, E>
where
    F: FnMut() -> Result<T, E>,
{
    let mut attempt = 0;
    loop {
        match operation() {
            Ok(result) => return Ok(result),
            Err(err) => {
                attempt += 1;
                if attempt >= max_attempts {
                    return Err(err);
                }
                
                // Calculate delay with exponential backoff and jitter
                let delay_ms = exponential_backoff(initial_delay_ms, 2, attempt - 1);
                let jittered_delay_ms = jitter_ms(delay_ms);
                
                // Sleep for the calculated delay
                thread::sleep(Duration::from_millis(jittered_delay_ms));
            }
        }
    }
}
