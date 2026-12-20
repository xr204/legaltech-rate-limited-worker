use std::env;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobKind {
    MatterIntake,
    SignedDocumentDelivery,
    DeadlineFollowUp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalJob {
    pub matter_id: String,
    pub kind: JobKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerError {
    MissingApiKey,
    Api { code: String, message: String },
    Transport(String),
}

pub struct QueueRequest {
    pub method: &'static str,
    pub path: &'static str,
    pub body: String,
    pub authorization: String,
}

pub fn consume_request(queue: &str, max_messages: u32) -> Result<QueueRequest, WorkerError> {
    let key = env::var("INFRAI_API_KEY").map_err(|_| WorkerError::MissingApiKey)?;
    Ok(QueueRequest {
        method: "POST", // POST /v1/queue/consume
        path: "/v1/queue/consume",
        body: format!("{{\"queue\":\"{queue}\",\"max_messages\":{max_messages},\"visibility_timeout\":30}}"),
        authorization: format!("Bearer {key}"),
    })
}

pub fn acknowledge_request(queue: &str, message_id: &str) -> Result<QueueRequest, WorkerError> {
    let key = env::var("INFRAI_API_KEY").map_err(|_| WorkerError::MissingApiKey)?;
    Ok(QueueRequest {
        method: "POST",
        path: "/v1/queue/ack",
        body: format!("{{\"queue\":\"{queue}\",\"message_id\":\"{message_id}\"}}"),
        authorization: format!("Bearer {key}"),
    })
}

pub fn decide(job: &LegalJob) -> &'static str {
    match job.kind {
        JobKind::MatterIntake => "matter-recorded",
        JobKind::SignedDocumentDelivery => "signed-document-delivered",
        JobKind::DeadlineFollowUp => "deadline-follow-up-scheduled",
    }
}

pub fn retry_delay_ms(attempt: u32, retry_after_seconds: Option<u64>) -> u64 {
    retry_after_seconds.map(|seconds| seconds * 1000).unwrap_or_else(|| {
        100u64.saturating_mul(2u64.saturating_pow(attempt.min(10)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadline_jobs_schedule_follow_up() {
        let job = LegalJob { matter_id: "matter-42".into(), kind: JobKind::DeadlineFollowUp };
        assert_eq!(decide(&job), "deadline-follow-up-scheduled");
    }

    #[test]
    fn retry_honours_server_delay() {
        assert_eq!(retry_delay_ms(4, Some(3)), 3000);
    }
}
