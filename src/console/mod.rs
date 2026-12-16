mod inspire;
mod maintenance;
mod workflows;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .command("workflows:run-due")
        .every_minute()
        .without_overlapping();
}
