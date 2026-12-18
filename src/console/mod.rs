mod inspire;
mod maintenance;
mod mirrors;
mod runner;
mod workflows;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .command("workflows:run-due")
        .every_minute()
        .without_overlapping();
    schedule
        .command("mirrors:sync")
        .every_fifteen_minutes()
        .without_overlapping();
}
