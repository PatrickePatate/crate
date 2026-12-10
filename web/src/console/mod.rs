mod invite;

use laravel::schedule::{self, Schedule};

/// Sans identifiants S3 la sauvegarde est sautée (pas d'erreur).
async fn s3_configured() -> bool {
    ["AWS_BUCKET", "AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY"]
        .iter()
        .all(|key| std::env::var(key).is_ok_and(|value| !value.trim().is_empty()))
}

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("backup:clean").daily_at("01:00").when(s3_configured);
    schedule.command("backup:run").daily_at("01:30").when(s3_configured);
}
