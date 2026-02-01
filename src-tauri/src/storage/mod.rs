use anyhow::Result;
use directories::ProjectDirs;
use std::path::PathBuf;

pub struct AppStorage {
    pub base_path: PathBuf,
}

impl AppStorage {
    pub fn new() -> Result<Self> {
        let base_path = Self::default_path()?;
        std::fs::create_dir_all(&base_path)?;
        
        Ok(Self { base_path })
    }

    pub fn with_path(path: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&path)?;
        Ok(Self { base_path: path })
    }

    fn default_path() -> Result<PathBuf> {
        if let Some(proj_dirs) = ProjectDirs::from("com", "mailagent", "MailAgent") {
            Ok(proj_dirs.data_dir().to_path_buf())
        } else {
            // Fallback to home directory
            let home = dirs::home_dir()
                .ok_or_else(|| anyhow::anyhow!("Could not find home directory"))?;
            Ok(home.join("Library").join("Application Support").join("MailAgent"))
        }
    }

    /// Get path for user-specific data
    pub fn user_path(&self, user_id: i64) -> PathBuf {
        self.base_path.join("users").join(user_id.to_string())
    }

    /// Get path for user's SQLite database
    pub fn user_db_path(&self, user_id: i64) -> PathBuf {
        self.user_path(user_id).join("db.sqlite")
    }

    /// Get path for user's vector store
    pub fn user_vectors_path(&self, user_id: i64) -> PathBuf {
        self.user_path(user_id).join("vectors")
    }

    /// Get path for user's emails
    pub fn user_emails_path(&self, user_id: i64) -> PathBuf {
        self.user_path(user_id).join("emails")
    }

    /// Get path for specific email
    pub fn email_path(&self, user_id: i64, email_id: i64) -> PathBuf {
        self.user_emails_path(user_id).join(email_id.to_string())
    }

    /// Get path for email body
    pub fn email_body_path(&self, user_id: i64, email_id: i64) -> PathBuf {
        self.email_path(user_id, email_id).join("body.txt")
    }

    /// Get path for email attachments
    pub fn email_attachments_path(&self, user_id: i64, email_id: i64) -> PathBuf {
        self.email_path(user_id, email_id).join("attachments")
    }

    /// Get path for extracted text files
    pub fn user_extracted_path(&self, user_id: i64) -> PathBuf {
        self.user_path(user_id).join("extracted")
    }

    /// Get path for logs
    pub fn logs_path(&self) -> PathBuf {
        self.base_path.join("logs")
    }

    /// Get path for user's automation logs
    pub fn user_automation_logs_path(&self, user_id: i64) -> PathBuf {
        self.user_path(user_id).join("logs").join("automation_runs")
    }

    /// Get path for global users database (stores user list for login)
    pub fn global_db_path(&self) -> PathBuf {
        self.base_path.join("mailagent.sqlite")
    }

    /// Create all necessary directories for a user
    pub fn create_user_directories(&self, user_id: i64) -> Result<()> {
        let paths = [
            self.user_path(user_id),
            self.user_vectors_path(user_id),
            self.user_emails_path(user_id),
            self.user_extracted_path(user_id),
            self.user_automation_logs_path(user_id),
        ];

        for path in paths {
            std::fs::create_dir_all(&path)?;
        }

        Ok(())
    }

    /// Delete all user data
    pub fn delete_user_data(&self, user_id: i64) -> Result<()> {
        let user_path = self.user_path(user_id);
        if user_path.exists() {
            std::fs::remove_dir_all(&user_path)?;
        }
        Ok(())
    }
}
