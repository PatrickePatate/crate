use laravel::config::Env;
use laravel_backup::{Config, NotificationChannels};

/// Sauvegarde quotidienne : base SQLite (dump) + pochettes, vers le disque `s3`.
pub fn backup(env: &Env) -> Config {
    let mut config = Config::from_env(env);
    let covers = env.get::<String>("CRATE_COVERS").unwrap_or_else(|| "storage/app/covers".into());

    let avatars = env.get::<String>("CRATE_AVATARS").unwrap_or_else(|| "storage/app/avatars".into());
    config.backup.source.files.include = Some(vec![covers.into(), avatars.into()]);
    config.backup.source.databases = vec!["sqlite".into()];
    config.backup.destination.disks = vec!["s3".into()];
    config.monitor_backups[0].disks = vec!["s3".into()];
    // Pas de mail configuré : les échecs vont dans les logs.
    config.notifications.notifications = NotificationChannels {
        backup_has_failed: vec![],
        unhealthy_backup_was_found: vec![],
        cleanup_has_failed: vec![],
        backup_was_successful: vec![],
        healthy_backup_was_found: vec![],
        cleanup_was_successful: vec![],
    };
    // Garde 30 jours, rien au-delà.
    let keep = &mut config.cleanup.default_strategy;
    keep.keep_all_backups_for_days = 30;
    keep.keep_daily_backups_for_days = 0;
    keep.keep_weekly_backups_for_weeks = 0;
    keep.keep_monthly_backups_for_months = 0;
    keep.keep_yearly_backups_for_years = 0;

    config
}
