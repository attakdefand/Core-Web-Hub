# Jobs Worker

The Jobs Worker is a background processing service responsible for executing asynchronous tasks, scheduled jobs, and handling event-driven workflows in the Core Web platform.

## 🏗️ Architecture

The Jobs Worker is built using the Tokio async runtime and provides:

- **Task Queue Processing**: Redis-based job queue with priority support
- **Scheduled Jobs**: Cron-like scheduling for recurring tasks
- **Event Handling**: Processing of system events and notifications
- **Retry Mechanisms**: Automatic retry with exponential backoff
- **Observability**: OpenTelemetry tracing and metrics for job execution

## 🔧 Configuration

The Jobs Worker can be configured through:

1. **Environment Variables**: Defined in `.env` file
2. **Configuration Files**: YAML/JSON files in the `configs/` directory
3. **Command Line Arguments**: Passed to the binary at startup

### Key Configuration Options

| Option | Environment Variable | Default | Description |
|--------|---------------------|---------|-------------|
| Redis URL | `REDIS_URL` | redis://localhost:6379 | Redis connection for job queue |
| Worker Threads | `WORKER_THREADS` | 4 | Number of concurrent worker threads |
| Queue Name | `WORKER_QUEUE_NAME` | default | Name of the job queue to process |
| Max Retries | `WORKER_MAX_RETRIES` | 3 | Maximum retry attempts for failed jobs |

## 📦 Job Types

### 1. Background Processing Jobs
Long-running tasks that shouldn't block the main web server:

- Image processing and optimization
- Report generation
- Data export/import operations
- Email/SMS notifications

### 2. Scheduled Jobs
Recurring tasks executed on a schedule:

- Database cleanup and maintenance
- Analytics aggregation
- Backup operations
- Health check reports

### 3. Event-Driven Jobs
Tasks triggered by system events:

- User registration follow-up
- Payment processing
- Inventory updates
- Audit logging

## 🛠️ Job Implementation

### Creating a New Job

```rust
use core_jobs::{Job, JobContext, JobResult};

pub struct EmailNotificationJob {
    pub recipient: String,
    pub subject: String,
    pub body: String,
}

#[async_trait]
impl Job for EmailNotificationJob {
    async fn execute(&self, ctx: &JobContext) -> JobResult {
        // Send email implementation
        email_service::send(&self.recipient, &self.subject, &self.body)
            .await
            .map_err(|e| JobError::ExecutionFailed(e.to_string()))
    }
    
    fn name(&self) -> &str {
        "email_notification"
    }
}
```

### Scheduling a Job

```rust
// One-time job
job_queue.enqueue(EmailNotificationJob {
    recipient: "user@example.com".to_string(),
    subject: "Welcome!".to_string(),
    body: "Thanks for joining us!".to_string(),
}).await?;

// Scheduled job
job_scheduler.schedule("0 9 * * *" /* daily at 9 AM */, EmailNotificationJob {
    recipient: "user@example.com".to_string(),
    subject: "Daily Report".to_string(),
    body: "Your daily summary...".to_string(),
}).await?;
```

## 🔍 Monitoring & Observability

The Jobs Worker provides comprehensive monitoring capabilities:

### Metrics
- Job execution time histograms
- Success/failure counters
- Queue depth gauges
- Worker utilization metrics

### Tracing
- Distributed tracing for job execution
- Context propagation between jobs
- Error tracing with stack traces

### Logging
- Structured logging with job context
- Log level configuration
- Audit trails for sensitive operations

## ⚡ Performance Optimization

### Concurrency Control
- Adjustable worker thread count
- Queue prefetch limits
- Resource pooling for database connections

### Memory Management
- Efficient serialization/deserialization
- Memory leak prevention
- Garbage collection optimization

### Error Handling
- Graceful degradation
- Circuit breaker patterns
- Dead letter queue for failed jobs

## 🛡️ Security Considerations

### Job Isolation
- Sandboxed job execution
- Resource limits per job
- Permission boundaries

### Data Protection
- Encryption at rest for sensitive job data
- Secure credential handling
- Audit logging for job operations

## 📚 Related Documentation

- [Deployment Guide](Deployment.md) - Deploying the Jobs Worker
- [Monitoring Guide](Monitoring.md) - Observability setup
- [Configuration Guide](Configuration.md) - Configuration options
- [Development Setup](Development-Setup.md) - Setting up for development

## 🆘 Troubleshooting

Common issues and solutions:

1. **Jobs not processing**
   - Check Redis connection
   - Verify worker is running
   - Review job queue configuration

2. **Memory leaks**
   - Monitor memory usage metrics
   - Check for circular references
   - Review job implementation for resource cleanup

3. **Performance bottlenecks**
   - Analyze job execution time metrics
   - Check database connection pooling
   - Review concurrency settings

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).