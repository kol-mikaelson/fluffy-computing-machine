use crate::config::{Config, EmailConfig, WebhookConfig};
use anyhow::{Result, anyhow};
use log::{info, warn, error};
#[cfg(feature = "desktop-notifications")]
use notify_rust::{Notification, Urgency};
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone)]
pub enum NotificationLevel {
    Info,
    Success,
    Warning,
    Error,
}

impl NotificationLevel {
    fn to_urgency(&self) -> NotificationLevel {
        match self {
            NotificationLevel::Info => NotificationLevel::Info,
            NotificationLevel::Success => NotificationLevel::Success,
            NotificationLevel::Warning => NotificationLevel::Warning,
            NotificationLevel::Error => NotificationLevel::Error,
        }
    }
}

#[derive(Debug)]
pub struct NotificationManager {
    config: Config,
}

impl NotificationManager {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub async fn send_notification(&self, title: &str, message: &str, level: NotificationLevel) -> Result<()> {
        let mut sent_any = false;

        // Desktop notification
        if self.config.notifications.desktop_enabled {
            if let Err(e) = self.send_desktop_notification(title, message, &level).await {
                error!("Failed to send desktop notification: {}", e);
            } else {
                sent_any = true;
            }
        }

        // Email notification
        if self.config.notifications.email_enabled {
            if let Some(email_config) = &self.config.email {
                if let Err(e) = self.send_email_notification(title, message, email_config).await {
                    error!("Failed to send email notification: {}", e);
                } else {
                    sent_any = true;
                }
            }
        }

        // Webhook notification
        if self.config.notifications.webhook_enabled {
            if let Some(webhook_config) = &self.config.webhook {
                if let Err(e) = self.send_webhook_notification(title, message, webhook_config).await {
                    error!("Failed to send webhook notification: {}", e);
                } else {
                    sent_any = true;
                }
            }
        }

        if !sent_any {
            warn!("No notification methods were successfully sent");
        }

        Ok(())
    }

    async fn send_desktop_notification(&self, title: &str, message: &str, _level: &NotificationLevel) -> Result<()> {
        #[cfg(feature = "desktop-notifications")]
        {
            let notifier = DesktopNotifier;
            notifier.send_notification(title, message).await
        }
        #[cfg(not(feature = "desktop-notifications"))]
        {
            info!("🔔 {}: {}", title, message);
            println!("🔔 {}: {}", title, message);
            Ok(())
        }
    }

    async fn send_email_notification(&self, title: &str, message: &str, config: &EmailConfig) -> Result<()> {
        // In production, you'd want to use a proper email library like lettre
        
        let email_body = format!(
            "Subject: {}\n\n{}\n\nSent from Class Attendance Agent",
            title, message
        );

        // For now, just log the email (you'd implement actual SMTP sending here)
        info!("Email notification (not actually sent in demo): {}", email_body);
        
        // TODO: Implement actual email sending with lettre crate
        // Uncomment when lettre is added to Cargo.toml:
        /*
        use lettre::{Message, SmtpTransport, Transport};
        
        let email = Message::builder()
            .from(config.from_address.parse()?)
            .to(config.to_addresses.first().unwrap().parse()?)
            .subject(title)
            .body(message.to_string())?;

        let mailer = SmtpTransport::relay(&config.smtp_server)?
            .port(config.smtp_port)
            .credentials(config.username.clone(), config.password.clone())
            .build();

        mailer.send(&email)?;
        */

        Ok(())
    }

    async fn send_webhook_notification(&self, title: &str, message: &str, config: &WebhookConfig) -> Result<()> {
        use serde_json::json;
        
        let payload = json!({
            "title": title,
            "message": message,
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "source": "class-attendance-agent"
        });

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .build()?;

        let response = client
            .post(&config.url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| anyhow!("Failed to send webhook: {}", e))?;

        if response.status().is_success() {
            info!("Webhook notification sent successfully");
            Ok(())
        } else {
            Err(anyhow!("Webhook returned status: {}", response.status()))
        }
    }

    // Convenience methods for common notifications
    pub async fn notify_class_joined(&self, course_code: &str) -> Result<()> {
        self.send_notification(
            "Class Joined",
            &format!("Successfully joined class: {}", course_code),
            NotificationLevel::Success,
        ).await
    }

    pub async fn notify_class_join_failed(&self, course_code: &str, error: &str) -> Result<()> {
        self.send_notification(
            "Class Join Failed",
            &format!("Failed to join class {}: {}", course_code, error),
            NotificationLevel::Error,
        ).await
    }

    pub async fn notify_upcoming_class(&self, course_code: &str, minutes_until: u64) -> Result<()> {
        self.send_notification(
            "Upcoming Class",
            &format!("{} starts in {} minutes", course_code, minutes_until),
            NotificationLevel::Info,
        ).await
    }

    pub async fn notify_login_success(&self) -> Result<()> {
        self.send_notification(
            "LMS Login",
            "Successfully logged into LMS",
            NotificationLevel::Success,
        ).await
    }

    pub async fn notify_login_failed(&self, error: &str) -> Result<()> {
        self.send_notification(
            "LMS Login Failed",
            &format!("Failed to login to LMS: {}", error),
            NotificationLevel::Error,
        ).await
    }

    pub async fn notify_agent_started(&self) -> Result<()> {
        self.send_notification(
            "Agent Started",
            "Class attendance agent is now running",
            NotificationLevel::Info,
        ).await
    }

    pub async fn notify_agent_stopped(&self) -> Result<()> {
        self.send_notification(
            "Agent Stopped",
            "Class attendance agent has stopped",
            NotificationLevel::Warning,
        ).await
    }

    pub async fn notify_daily_summary(&self, total_classes: usize, joined_classes: usize) -> Result<()> {
        let message = if joined_classes == total_classes {
            format!("Perfect attendance! Joined all {} classes today.", total_classes)
        } else {
            format!("Joined {} out of {} classes today.", joined_classes, total_classes)
        };

        self.send_notification(
            "Daily Summary",
            &message,
            if joined_classes == total_classes { NotificationLevel::Success } else { NotificationLevel::Info },
        ).await
    }

    // Test notification method
    pub async fn test_notifications(&self) -> Result<()> {
        info!("Testing notification systems...");
        
        self.send_notification(
            "Test Notification",
            "This is a test notification from the Class Attendance Agent",
            NotificationLevel::Info,
        ).await?;

        sleep(Duration::from_secs(2)).await;

        self.send_notification(
            "Test Success",
            "Success notification test",
            NotificationLevel::Success,
        ).await?;

        sleep(Duration::from_secs(2)).await;

        self.send_notification(
            "Test Warning",
            "Warning notification test",
            NotificationLevel::Warning,
        ).await?;

        info!("Notification tests completed");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[tokio::test]
    async fn test_notification_creation() {
        let config = Config::default();
        let notifier = NotificationManager::new(config);
        
        // This test would require actual notification systems to work
        // For now, just test that the struct can be created
        assert!(true);
    }
}
