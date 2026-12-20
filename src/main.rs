mod queue_worker;

use queue_worker::{decide, retry_delay_ms, JobKind, LegalJob};

fn main() {
    let jobs = [
        LegalJob { matter_id: "matter-100".into(), kind: JobKind::MatterIntake },
        LegalJob { matter_id: "matter-100".into(), kind: JobKind::SignedDocumentDelivery },
        LegalJob { matter_id: "matter-100".into(), kind: JobKind::DeadlineFollowUp },
    ];
    for job in jobs {
        println!("{}: {}", job.matter_id, decide(&job));
    }
    println!("429 backoff at attempt 2: {}ms", retry_delay_ms(2, None));
}
