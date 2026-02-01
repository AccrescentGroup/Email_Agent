use anyhow::Result;
use sqlx::{Pool, Sqlite};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{self, Duration};

use super::executor::AutomationExecutor;

pub struct AutomationScheduler {
    pool: Arc<Mutex<Option<Pool<Sqlite>>>>,
    running: Arc<Mutex<bool>>,
}

impl AutomationScheduler {
    pub fn new(pool: Arc<Mutex<Option<Pool<Sqlite>>>>) -> Self {
        Self {
            pool,
            running: Arc::new(Mutex::new(false)),
        }
    }

    /// Start the scheduler in a background task
    pub async fn start(&self) {
        let mut running = self.running.lock().await;
        if *running {
            return;
        }
        *running = true;
        drop(running);

        let pool = Arc::clone(&self.pool);
        let running = Arc::clone(&self.running);

        tokio::spawn(async move {
            let mut interval = time::interval(Duration::from_secs(60)); // Check every minute

            loop {
                interval.tick().await;

                let is_running = *running.lock().await;
                if !is_running {
                    break;
                }

                // Get pool
                let pool_guard = pool.lock().await;
                let db_pool = match pool_guard.as_ref() {
                    Some(p) => p.clone(),
                    None => continue,
                };
                drop(pool_guard);

                // Check for due automations
                if let Err(e) = Self::check_and_run_automations(&db_pool).await {
                    tracing::error!("Error checking automations: {}", e);
                }
            }
        });
    }

    /// Stop the scheduler
    pub async fn stop(&self) {
        let mut running = self.running.lock().await;
        *running = false;
    }

    /// Check for automations that need to run
    async fn check_and_run_automations(pool: &Pool<Sqlite>) -> Result<()> {
        // Get enabled automations with schedules
        let automations: Vec<(String, i64, String, Option<String>)> = sqlx::query_as(
            "SELECT id, user_id, prompt, schedule_cron FROM automations 
             WHERE enabled = 1 AND schedule_cron IS NOT NULL"
        )
        .fetch_all(pool)
        .await?;

        for (automation_id, user_id, prompt, schedule_cron) in automations {
            if let Some(cron_expr) = schedule_cron {
                if Self::should_run_now(&cron_expr) {
                    tracing::info!("Running scheduled automation: {}", automation_id);
                    
                    let executor = AutomationExecutor::new(pool.clone(), user_id);
                    
                    if let Err(e) = executor.execute(&automation_id, &prompt, false).await {
                        tracing::error!("Failed to execute automation {}: {}", automation_id, e);
                    }
                }
            }
        }

        Ok(())
    }

    /// Check if a cron expression indicates the automation should run now
    fn should_run_now(cron_expr: &str) -> bool {
        // Simplified cron parsing - in production use the `cron` crate
        let parts: Vec<&str> = cron_expr.split_whitespace().collect();
        
        if parts.is_empty() {
            return false;
        }

        // Handle simple schedule strings
        match cron_expr.to_lowercase().as_str() {
            "every hour" => {
                let now = chrono::Utc::now();
                now.format("%M").to_string() == "00"
            }
            "every 30 minutes" => {
                let now = chrono::Utc::now();
                let minute = now.format("%M").to_string();
                minute == "00" || minute == "30"
            }
            "every 15 minutes" => {
                let now = chrono::Utc::now();
                let minute: i32 = now.format("%M").to_string().parse().unwrap_or(0);
                minute % 15 == 0
            }
            _ => false,
        }
    }
}
