use serde::{Deserialize, Serialize};
use std::path::Path;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub lms: LmsConfig,
    pub schedule: ScheduleConfig,
    pub browser: BrowserConfig,
    pub webdriver: WebDriverConfig,
    pub notifications: NotificationConfig,
    pub email: Option<EmailConfig>,
    pub webhook: Option<WebhookConfig>,
    pub logging: LoggingConfig,
    pub courses: Vec<CourseConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LmsConfig {
    pub base_url: String,
    pub login_page: String,
    pub dashboard_page: String,
    pub session_timeout_minutes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleConfig {
    pub check_interval_seconds: u64,
    pub join_before_minutes: u64,
    pub check_frequency_cron: String,
    pub consecutive_class_buffer_minutes: u64,
    pub stay_in_consecutive_classes: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserConfig {
    pub headless: bool,
    pub window_width: u32,
    pub window_height: u32,
    pub wait_timeout_seconds: u64,
    pub page_load_timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebDriverConfig {
    pub port: u16,
    pub browser_name: String,
    pub chrome_options: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    pub desktop_enabled: bool,
    pub email_enabled: bool,
    pub webhook_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailConfig {
    pub smtp_server: String,
    pub smtp_port: u16,
    pub username: String,
    pub password: String,
    pub from_address: String,
    pub to_addresses: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookConfig {
    pub url: String,
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file_path: String,
    pub max_file_size_mb: u64,
    pub max_files: u32,
    pub console_output: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseConfig {
    pub code: String,
    pub name: String,
    pub schedule: Vec<ClassSchedule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassSchedule {
    pub day: String,
    pub time: String,
    pub duration_minutes: u64,
}

impl Config {
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    pub fn load_from_env() -> Result<Self> {
        dotenvy::dotenv().ok();
        
        // Load base config from file
        let mut config = Self::load_from_file("config/config.yaml")?;
        
        // Override with environment variables
        if let Ok(username) = std::env::var("LMS_USERNAME") {
            // Note: Password should be handled more securely in production
            // This is just for demonstration
        }
        
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        // Validate LMS URL
        if self.lms.base_url.is_empty() {
            anyhow::bail!("LMS base URL cannot be empty");
        }

        // Validate schedule
        if self.schedule.check_interval_seconds == 0 {
            anyhow::bail!("Check interval must be greater than 0");
        }

        // Validate courses
        if self.courses.is_empty() {
            anyhow::bail!("At least one course must be configured");
        }

        for course in &self.courses {
            if course.code.is_empty() {
                anyhow::bail!("Course code cannot be empty");
            }
            if course.schedule.is_empty() {
                anyhow::bail!("Course {} must have at least one schedule", course.code);
            }
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            lms: LmsConfig {
                base_url: "https://your-lms-website.com".to_string(),
                login_page: "/login".to_string(),
                dashboard_page: "/dashboard".to_string(),
                session_timeout_minutes: 120,
            },
            schedule: ScheduleConfig {
                check_interval_seconds: 30,
                join_before_minutes: 5,
                check_frequency_cron: "0 */5 * * *".to_string(),
                consecutive_class_buffer_minutes: 2,
                stay_in_consecutive_classes: true,
            },
            browser: BrowserConfig {
                headless: false,
                window_width: 1920,
                window_height: 1080,
                wait_timeout_seconds: 30,
                page_load_timeout_seconds: 60,
            },
            webdriver: WebDriverConfig {
                port: 4444,
                browser_name: "chrome".to_string(),
                chrome_options: vec![
                    "--no-sandbox".to_string(),
                    "--disable-dev-shm-usage".to_string(),
                    "--disable-gpu".to_string(),
                    "--disable-extensions".to_string(),
                ],
            },
            notifications: NotificationConfig {
                desktop_enabled: true,
                email_enabled: false,
                webhook_enabled: false,
            },
            email: None,
            webhook: None,
            logging: LoggingConfig {
                level: "info".to_string(),
                file_path: "logs/attendance.log".to_string(),
                max_file_size_mb: 10,
                max_files: 5,
                console_output: true,
            },
            courses: vec![],
        }
    }
}
