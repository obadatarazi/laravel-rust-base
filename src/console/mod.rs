mod admin;
mod inspire;
mod openapi_generate;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("admin:prune-tokens").daily();
}
