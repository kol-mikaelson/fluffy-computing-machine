pub mod config;
pub mod schedule;
pub mod lms_automator;
pub mod notifications;

use anyhow::Result;
use flexi_logger::{Logger, Duplicate, WriteMode, Criterion};
use log::{info, warn, error};
use std::fs;

pub fn setup_logging(config: &config::Config) -> Result<()> {
    // Create logs directory if it doesn't exist
    if let Some(parent) = std::path::Path::new(&config.logging.file_path).parent() {
        fs::create_dir_all(parent)?;
    }

    let mut logger = Logger::try_with_str(&config.logging.level)?
        .use_utc()
        .log_to_file(flexi_logger::FileSpec::default())
        .write_mode(WriteMode::BufferAndFlush)
        .duplicate_to_stderr(if config.logging.console_output { 
            Duplicate::Info 
        } else { 
            Duplicate::None 
        });

    if config.logging.max_file_size_mb > 0 {
        logger = logger.rotate(
            Criterion::Size(config.logging.max_file_size_mb * 1_048_576), // Convert MB to bytes
            flexi_logger::Naming::Timestamps,
            flexi_logger::Cleanup::KeepLogFiles(config.logging.max_files as usize),
        );
    }

    logger.start()?;

    info!("Logging initialized at level: {}", config.logging.level);
    Ok(())
}

pub fn validate_environment() -> Result<()> {
    // Check required environment variables
    if std::env::var("LMS_USERNAME").is_err() {
        return Err(anyhow::anyhow!("LMS_USERNAME environment variable is required"));
    }

    if std::env::var("LMS_PASSWORD").is_err() {
        return Err(anyhow::anyhow!("LMS_PASSWORD environment variable is required"));
    }

    info!("Environment validation passed");
    Ok(())
}

pub struct ClassAttendanceAgent {
    config: config::Config,
    schedule_manager: schedule::ScheduleManager,
    lms_automator: lms_automator::LMSAutomator,
    notification_manager: notifications::NotificationManager,
}

impl ClassAttendanceAgent {
    pub async fn new() -> Result<Self> {
        // Load configuration
        let config = config::Config::load_from_env()?;
        config.validate()?;

        // Setup logging
        setup_logging(&config)?;

        // Validate environment
        validate_environment()?;

        // Initialize components
        let schedule_manager = schedule::ScheduleManager::new(config.clone())?;
        let lms_automator = lms_automator::LMSAutomator::new(config.clone());
        let notification_manager = notifications::NotificationManager::new(config.clone());

        info!("AttendanceAgent initialized successfully");

        Ok(Self {
            config,
            schedule_manager,
            lms_automator,
            notification_manager,
        })
    }

    pub async fn start(&mut self) -> Result<()> {
        info!("Starting attendance agent...");
        
        // Send startup notification
        self.notification_manager.notify_agent_started().await?;

        // Main loop
        let mut last_check = std::time::Instant::now();
        let check_interval = std::time::Duration::from_secs(self.config.schedule.check_interval_seconds);

        loop {
            // Check if it's time to look for classes
            if last_check.elapsed() >= check_interval {
                if let Err(e) = self.check_and_join_classes().await {
                    error!("Error in main loop: {}", e);
                }
                last_check = std::time::Instant::now();
            }

            // Reset daily status at midnight
            self.schedule_manager.reset_daily_status();

            // Sleep for a short duration to prevent busy-waiting
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
    }

    async fn check_and_join_classes(&mut self) -> Result<()> {
        // Collect classes to join first to avoid borrowing issues
        let classes_to_join: Vec<_> = self.schedule_manager.get_classes_to_join().into_iter().collect();
        
        // Create a list of course codes to mark as joined
        let mut joined_courses: Vec<String> = Vec::new();
        
        // Join new classes
        for class in classes_to_join {
            let course_code = class.course_code.clone();
            info!("Joining class: {}", course_code);
            
            match self.lms_automator.join_class(&course_code).await {
                Ok(_) => {
                    joined_courses.push(course_code.clone());
                    info!("Successfully joined class: {}", course_code);
                }
                Err(e) => {
                    error!("Failed to join class {}: {}", course_code, e);
                    self.notification_manager.notify_login_failed(&format!("Failed to join class {}: {}", course_code, e)).await?;
                }
            }
        }
        
        // Mark all joined courses in schedule manager
        for course_code in joined_courses {
            self.schedule_manager.mark_class_joined(&course_code);
            self.notification_manager.notify_class_joined(&course_code).await?;
        }
        
        // Handle consecutive classes after joining all classes
        let current_classes = self.schedule_manager.get_current_classes();
        if !current_classes.is_empty() {
            if let Ok(handled) = self.lms_automator.check_and_handle_consecutive_classes(&self.schedule_manager).await {
                if handled {
                    return Ok(());
                }
            }
        }
        
        Ok(())
    }

    async fn join_class(&mut self, course_code: &str) -> Result<()> {
        // Join the class using LMS automator
        self.lms_automator.join_class(course_code).await?;
        
        // Mark as joined in schedule
        self.schedule_manager.mark_class_joined(course_code);
        
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        info!("Shutting down attendance agent...");
        
        // Leave any current classes
        if self.lms_automator.is_logged_in() {
            if let Err(e) = self.lms_automator.leave_class().await {
                warn!("Error leaving class during shutdown: {}", e);
            }
        }

        // Cleanup WebDriver
        self.lms_automator.cleanup().await;

        // Send shutdown notification
        if let Err(e) = self.notification_manager.notify_agent_stopped().await {
            warn!("Failed to send shutdown notification: {}", e);
        }

        info!("Attendance agent shutdown complete");
        Ok(())
    }

    pub fn get_status(&self) -> schedule::ScheduleStatus {
        self.schedule_manager.get_status_summary()
    }

    pub async fn test_notifications(&self) -> Result<()> {
        self.notification_manager.test_notifications().await
    }

    pub async fn force_join_class(&mut self, course_code: &str) -> Result<()> {
        info!("Force joining class: {}", course_code);
        self.join_class(course_code).await
    }

    pub async fn leave_current_class(&mut self) -> Result<()> {
        if self.lms_automator.is_logged_in() {
            self.lms_automator.leave_class().await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_agent_creation() {
        // This test would require proper config setup
        // For now, just test that the module compiles
        assert!(true);
    }
}
