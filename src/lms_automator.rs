use thirtyfour::{By, WebDriver};
use thirtyfour::common::capabilities::chrome::ChromeCapabilities;
use crate::schedule;
use std::time::Duration;
use anyhow::{Result, anyhow};
use tokio::time::sleep;
use log::{info, warn, error, debug};
use crate::config::Config;

pub struct LMSAutomator {
    driver: Option<WebDriver>,
    config: Config,
    logged_in: bool,
}

impl LMSAutomator {
    pub fn new(config: Config) -> Self {
        Self {
            driver: None,
            config,
            logged_in: false,
        }
    }

    pub async fn setup_driver(&mut self) -> Result<()> {
        info!("Setting up WebDriver...");
        
        let mut caps = ChromeCapabilities::new();
        
        // Add Chrome options
        if self.config.browser.headless {
            caps.add_chrome_arg("--headless");
        }
        
        caps.add_chrome_arg("--no-sandbox");
        caps.add_chrome_arg("--disable-dev-shm-usage");
        caps.add_chrome_arg("--disable-gpu");
        caps.add_chrome_arg("--disable-extensions");
        caps.add_chrome_arg(&format!("--window-size={},{}", 
            self.config.browser.window_width, 
            self.config.browser.window_height));
        
        // Add custom Chrome options from config
        for option in &self.config.webdriver.chrome_options {
            caps.add_chrome_arg(option);
        }

        // Create WebDriver instance
        let driver = WebDriver::new("http://localhost:4444", caps).await
            .map_err(|e| anyhow!("Failed to create WebDriver: {}", e))?;

        // Set timeouts
        driver.set_implicit_wait_timeout(Duration::from_secs(self.config.browser.wait_timeout_seconds)).await?;
        driver.set_page_load_timeout(Duration::from_secs(self.config.browser.page_load_timeout_seconds)).await?;

        self.driver = Some(driver);
        info!("WebDriver setup completed successfully");
        Ok(())
    }

    pub async fn login(&mut self) -> Result<()> {
        if self.driver.is_none() {
            self.setup_driver().await?;
        }

        let driver = self.driver.as_ref().unwrap();
        
        // Get credentials from environment
        let username = std::env::var("LMS_USERNAME")
            .map_err(|_| anyhow!("LMS_USERNAME environment variable not set"))?;
        let password = std::env::var("LMS_PASSWORD")
            .map_err(|_| anyhow!("LMS_PASSWORD environment variable not set"))?;

        // Navigate to login page
        let login_url = format!("{}{}", self.config.lms.base_url, self.config.lms.login_page);
        info!("Navigating to login page: {}", login_url);
        
        driver.goto(&login_url).await
            .map_err(|e| anyhow!("Failed to navigate to login page: {}", e))?;

        // Wait for page to load
        sleep(Duration::from_secs(2)).await;

        // Find and fill username field
        let username_selector = std::env::var("LOGIN_USERNAME_SELECTOR")
            .unwrap_or_else(|_| "input[name='username']".to_string());
        
        let username_field = driver.find(By::Css(&username_selector)).await
            .map_err(|e| anyhow!("Failed to find username field: {}", e))?;
        
        username_field.send_keys(&username).await
            .map_err(|e| anyhow!("Failed to enter username: {}", e))?;

        // Find and fill password field
        let password_selector = std::env::var("LOGIN_PASSWORD_SELECTOR")
            .unwrap_or_else(|_| "input[name='password']".to_string());
        
        let password_field = match driver.find(By::Css(&password_selector)).await {
            Ok(field) => field,
            Err(e) => return Err(anyhow!("Failed to find password field: {}", e)),
        };
        
        password_field.send_keys(&password).await
            .map_err(|e| anyhow!("Failed to enter password: {}", e))?;

        // Find and click login button
        let button_selector = std::env::var("LOGIN_BUTTON_SELECTOR")
            .unwrap_or_else(|_| "button[type='submit']".to_string());
        
        let login_button = driver.find(By::Css(&button_selector)).await
            .map_err(|e| anyhow!("Failed to find login button: {}", e))?;
        
        login_button.click().await
            .map_err(|e| anyhow!("Failed to click login button: {}", e))?;

        // Wait for login to complete
        sleep(Duration::from_secs(5)).await;

        // Verify login success by checking URL
        let current_url = driver.current_url().await?;
        let expected_url_part = &self.config.lms.dashboard_page;
        
        if current_url.as_str().contains(expected_url_part) {
            self.logged_in = true;
            info!("Successfully logged into LMS");
            Ok(())
        } else {
            error!("Login failed - current URL: {}", current_url);
            Err(anyhow!("Login verification failed"))
        }
    }

    pub async fn join_class(&mut self, course_code: &str) -> Result<()> {
        if !self.logged_in {
            self.login().await?;
        }

        let driver = self.driver.as_ref().unwrap();
        
        info!("Attempting to join class: {}", course_code);

        // Navigate to dashboard
        let dashboard_url = format!("{}{}", self.config.lms.base_url, self.config.lms.dashboard_page);
        driver.goto(&dashboard_url).await
            .map_err(|e| anyhow!("Failed to navigate to dashboard: {}", e))?;

        sleep(Duration::from_secs(3)).await;

        // Look for course link (this needs to be customized for your LMS)
        // Try multiple selectors that might contain the course code
        let course_selectors = vec![
            format!("//*[contains(text(), '{}')]", course_code),
            format!("//*[contains(@href, '{}')]", course_code),
            format!("//*[contains(@class, 'course') and contains(text(), '{}')]", course_code),
        ];

        let mut course_found = false;
        for selector in course_selectors {
            match driver.find(By::XPath(&selector)).await {
                Ok(element) => {
                    debug!("Found course element with selector: {}", selector);
                    element.click().await
                        .map_err(|e| anyhow!("Failed to click course link: {}", e))?;
                    course_found = true;
                    break;
                }
                Err(_) => continue,
            }
        }

        if !course_found {
            return Err(anyhow!("Could not find course {} on dashboard", course_code));
        }

        sleep(Duration::from_secs(3)).await;

        // Look for join class button (customize for your LMS)
        let join_selectors = vec![
            "//button[contains(text(), 'Join')]",
            "//button[contains(text(), 'Enter')]",
            "//button[contains(text(), 'Start')]",
            "//a[contains(text(), 'Join')]",
            "//a[contains(text(), 'Enter Class')]",
            "//*[contains(@class, 'join')]",
            "//*[contains(@class, 'enter')]",
        ];

        let mut join_found = false;
        for selector in join_selectors {
            match driver.find(By::XPath(selector)).await {
                Ok(element) => {
                    debug!("Found join button with selector: {}", selector);
                    element.click().await
                        .map_err(|e| anyhow!("Failed to click join button: {}", e))?;
                    join_found = true;
                    break;
                }
                Err(_) => continue,
            }
        }

        if !join_found {
            return Err(anyhow!("Could not find join button for course {}", course_code));
        }

        // Wait for class to load
        sleep(Duration::from_secs(5)).await;

        // Verify we're in the class
        if self.is_in_class().await? {
            info!("Successfully joined class: {}", course_code);
            Ok(())
        } else {
            Err(anyhow!("Failed to verify class entry for {}", course_code))
        }
    }

    pub async fn is_in_class(&self) -> Result<bool> {
        let driver = self.driver.as_ref().unwrap();
        
        // Check for class indicators (customize for your LMS)
        let class_indicators = vec![
            "//*[contains(@class, 'class-room')]",
            "//*[contains(@class, 'video-conference')]",
            "//*[contains(@class, 'meeting')]",
            "//iframe[contains(@src, 'zoom')]",
            "//iframe[contains(@src, 'meet')]",
            "//iframe[contains(@src, 'teams')]",
        ];

        for indicator in class_indicators {
            match driver.find(By::XPath(indicator)).await {
                Ok(element) => {
                    if element.is_displayed().await.unwrap_or(false) {
                        return Ok(true);
                    }
                }
                Err(_) => continue,
            }
        }

        Ok(false)
    }

    pub async fn check_and_handle_consecutive_classes(&mut self, schedule_manager: &schedule::ScheduleManager) -> Result<bool> {
        let current_classes = schedule_manager.get_current_classes();
        
        if let Some(current_class) = current_classes.first() {
            if schedule_manager.should_stay_in_current_class(current_class) {
                info!("Staying in current class {} for consecutive class", current_class.course_code);
                
                // Check if we need to join the next class without leaving
                if let Some(next_class) = schedule_manager.get_next_class_after(current_class) {
                    info!("Preparing to join consecutive class: {}", next_class.course_code);
                    
                    // Try to join next class without leaving current one
                    // This might involve clicking a "next class" button or navigating within the same session
                    if let Err(e) = self.join_consecutive_class(&next_class.course_code).await {
                        warn!("Failed to join consecutive class {}: {}", next_class.course_code, e);
                        return Ok(false);
                    } else {
                        info!("Successfully joined consecutive class: {}", next_class.course_code);
                        return Ok(true);
                    }
                }
            }
        }
        
        Ok(false)
    }

    pub async fn join_consecutive_class(&mut self, course_code: &str) -> Result<()> {
        if self.driver.is_none() {
            return Err(anyhow!("WebDriver not initialized"));
        }

        let driver = self.driver.as_ref().unwrap();
        
        // Try to find and click "next class" or similar button
        // This is highly dependent on your LMS interface
        let next_class_selectors = vec![
            "//button[contains(text(), 'Next Class')]",
            "//button[contains(text(), 'Continue')]",
            "//button[contains(text(), 'Join Next')]",
            "//*[contains(@class, 'next-class')]",
            "//*[contains(@class, 'continue-session')]",
        ];

        for selector in next_class_selectors {
            match driver.find(By::XPath(selector)).await {
                Ok(element) => {
                    if element.is_displayed().await.unwrap_or(false) {
                        element.click().await
                            .map_err(|e| anyhow!("Failed to click next class button: {}", e))?;
                        
                        // Wait for the next class to load
                        tokio::time::sleep(Duration::from_secs(3)).await;
                        
                        // Verify we're in the new class
                        if self.is_in_class().await? {
                            info!("Successfully joined consecutive class: {}", course_code);
                            return Ok(());
                        }
                    }
                }
                Err(_) => continue,
            }
        }

        // If no next class button found, try to navigate to the course directly
        info!("No next class button found, navigating directly to course: {}", course_code);
        self.join_class(course_code).await
    }

    pub async fn leave_class(&mut self) -> Result<()> {
        if self.driver.is_none() {
            return Ok(()); // Already closed
        }

        let driver = self.driver.as_ref().unwrap();
        
        info!("Attempting to leave class");

        // Look for leave/exit buttons
        let leave_selectors = vec![
            "//button[contains(text(), 'Leave')]",
            "//button[contains(text(), 'Exit')]",
            "//button[contains(text(), 'End')]",
            "//button[contains(text(), 'Close')]",
            "//*[contains(@class, 'leave')]",
            "//*[contains(@class, 'exit')]",
        ];

        for selector in leave_selectors {
            match driver.find(By::XPath(selector)).await {
                Ok(element) => {
                    if element.is_displayed().await.unwrap_or(false) {
                        element.click().await
                            .map_err(|e| anyhow!("Failed to click leave button: {}", e))?;
                        info!("Successfully left class");
                        return Ok(());
                    }
                }
                Err(_) => continue,
            }
        }

        warn!("Could not find leave button, may already be out of class");
        Ok(())
    }

    pub async fn take_screenshot(&self, filename: &str) -> Result<()> {
        if let Some(driver) = &self.driver {
            let screenshot = driver.screenshot_as_png().await
                .map_err(|e| anyhow!("Failed to take screenshot: {}", e))?;
            
            std::fs::write(filename, screenshot)
                .map_err(|e| anyhow!("Failed to save screenshot: {}", e))?;
            
            info!("Screenshot saved: {}", filename);
            Ok(())
        } else {
            Err(anyhow!("WebDriver not initialized"))
        }
    }

    pub async fn cleanup(&mut self) {
        if let Some(driver) = self.driver.take() {
            if let Err(e) = driver.quit().await {
                error!("Error closing WebDriver: {}", e);
            } else {
                info!("WebDriver closed successfully");
            }
        }
        self.logged_in = false;
    }

    pub fn is_logged_in(&self) -> bool {
        self.logged_in
    }
}

#[async_trait::async_trait]
impl Drop for LMSAutomator {
    fn drop(&mut self) {
        // Note: This is not ideal as we can't use async in Drop
        // Consider using a proper shutdown method instead
        warn!("LMSAutomator dropped without explicit cleanup");
    }
}
