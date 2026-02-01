use std::sync::Mutex;
use chrono::Utc;

pub struct AutomationLogger {
    run_id: String,
    logs: Mutex<Vec<String>>,
}

impl AutomationLogger {
    pub fn new(run_id: &str) -> Self {
        Self {
            run_id: run_id.to_string(),
            logs: Mutex::new(Vec::new()),
        }
    }

    pub fn log(&self, message: &str) {
        let timestamp = Utc::now().format("%Y-%m-%d %H:%M:%S UTC");
        let log_line = format!("[{}] {}", timestamp, message);
        
        tracing::info!("[Automation {}] {}", self.run_id, message);
        
        if let Ok(mut logs) = self.logs.lock() {
            logs.push(log_line);
        }
    }

    pub fn get_logs(&self) -> Vec<String> {
        self.logs.lock().map(|l| l.clone()).unwrap_or_default()
    }

    pub fn save_to_file(&self, path: &std::path::Path) -> anyhow::Result<()> {
        let logs = self.get_logs();
        std::fs::write(path, logs.join("\n"))?;
        Ok(())
    }
}
