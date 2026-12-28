use std::time::Duration;

use jiff::Timestamp;
use tokio::time::MissedTickBehavior;

use super::database::format_moment;
use super::errors::Result;
use crate::app::Engine;

const TICK_EVERY: Duration = Duration::from_secs(60);

impl Engine {
    /// Runs until the program ends, with or without a window.
    pub async fn run_jobs(self) {
        let mut ticker = tokio::time::interval(TICK_EVERY);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            if let Err(error) = self.tick(self.now()).await {
                tracing::error!(job = "tick", cause = error.describe_cause(), "job failed");
            }
        }
    }

    /// The job `tick`: writes down that it ran.
    pub async fn tick(&self, now: Timestamp) -> Result<()> {
        self.database
            .run(move |connection| {
                connection.execute(
                    "INSERT INTO job_run (owner_id, name, last_started_at, last_finished_at)
                     SELECT id, 'tick', ?1, ?1 FROM owner WHERE true
                     ON CONFLICT (owner_id, name) DO UPDATE SET
                       last_started_at = excluded.last_started_at,
                       last_finished_at = excluded.last_finished_at",
                    [format_moment(now)],
                )?;
                Ok(())
            })
            .await
    }

    pub async fn read_last_tick(&self) -> Result<Option<String>> {
        self.database
            .run(|connection| {
                // One owner until Section 11, so the newest row is that owner's.
                Ok(connection.query_row(
                    "SELECT max(last_finished_at) FROM job_run
                     JOIN owner ON owner.id = job_run.owner_id WHERE name = 'tick'",
                    [],
                    |row| row.get(0),
                )?)
            })
            .await
    }
}
