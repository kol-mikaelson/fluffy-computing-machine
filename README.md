# Class Attendance Agent

A Rust-based automated agent that logs into your Learning Management System (LMS) and joins online classes on time.

## Features

- **Automated Login**: Securely logs into your LMS using stored credentials
- **Smart Scheduling**: Joins classes X minutes before they start
- **Multi-Course Support**: Handles multiple course codes and schedules
- **Notifications**: Desktop, email, and webhook notifications for class events
- **Web Automation**: Uses Selenium WebDriver for reliable browser automation
- **Cross-Platform**: Works on Windows, macOS, and Linux
- **Configurable**: YAML-based configuration with environment variable overrides

## Prerequisites

1. **Rust** (latest stable version)
2. **Chrome/Chromium** browser
3. **ChromeDriver** (auto-managed by the application)
4. **LMS Credentials** (username and password)

## Installation

### Clone and Build

```bash
git clone <repository-url>
cd class_attendance_agent
cargo build --release
```

The binary will be available at `target/release/attendance-agent`.

### Configuration

1. Copy the example configuration:
```bash
cp .env.example .env
```

2. Edit `.env` with your credentials:
```bash
LMS_USERNAME=your_username
LMS_PASSWORD=your_password
```

3. Configure your courses in `config/config.yaml`:
```yaml
courses:
  - code: "CS101"
    name: "Introduction to Computer Science"
    schedule:
      - day: "Monday"
        time: "09:00"
        duration_minutes: 60
```

4. Update LMS settings in `config/config.yaml`:
```yaml
lms:
  base_url: "https://your-university-lms.com"
  login_page: "/login"
  dashboard_page: "/dashboard"
```

## Usage

### Start the Agent

```bash
# Start with default settings
./target/release/attendance-agent start

# Start in headless mode (no browser window)
./target/release/attendance-agent start --headless

# Custom check interval and join timing
./target/release/attendance-agent start --interval 60 --join-before 10
```

### Other Commands

```bash
# Show current status
./target/release/attendance-agent status

# Show today's schedule
./target/release/attendance-agent schedule

# Test notifications
./target/release/attendance-agent test-notifications

# Force join a specific class
./target/release/attendance-agent join CS101

# Leave current class
./target/release/attendance-agent leave

# Validate configuration
./target/release/attendance-agent validate
```

## Configuration

### Main Config (`config/config.yaml`)

```yaml
# LMS Configuration
lms:
  base_url: "https://your-lms-website.com"
  login_page: "/login"
  dashboard_page: "/dashboard"
  session_timeout_minutes: 120

# Schedule Configuration
schedule:
  check_interval_seconds: 30
  join_before_minutes: 5

# Browser Configuration
browser:
  headless: false
  window_width: 1920
  window_height: 1080
  wait_timeout_seconds: 30

# Notification Settings
notifications:
  desktop_enabled: true
  email_enabled: false
  webhook_enabled: false

# Course Schedule
courses:
  - code: "CS101"
    name: "Introduction to Computer Science"
    schedule:
      - day: "Monday"
        time: "09:00"
        duration_minutes: 60
      - day: "Wednesday"
        time: "09:00"
        duration_minutes: 60
```

### Environment Variables (`.env`)

```bash
# Required
LMS_USERNAME=your_username
LMS_PASSWORD=your_password

# Optional - Custom selectors for your LMS
LOGIN_USERNAME_SELECTOR=input[name="username"]
LOGIN_PASSWORD_SELECTOR=input[name="password"]
LOGIN_BUTTON_SELECTOR=button[type="submit"]

# Optional - Email notifications
EMAIL_USERNAME=your_email@example.com
EMAIL_PASSWORD=your_app_password
```

## LMS Customization

The agent works with most LMS platforms, but you may need to customize the selectors:

### Common Selectors

```bash
# Username field
LOGIN_USERNAME_SELECTOR=input[name="username"]
LOGIN_USERNAME_SELECTOR=#username
LOGIN_USERNAME_SELECTOR=.username-input

# Password field
LOGIN_PASSWORD_SELECTOR=input[name="password"]
LOGIN_PASSWORD_SELECTOR=#password
LOGIN_PASSWORD_SELECTOR=.password-input

# Login button
LOGIN_BUTTON_SELECTOR=button[type="submit"]
LOGIN_BUTTON_SELECTOR=.login-btn
LOGIN_BUTTON_SELECTOR=#login-button
```

### Course and Join Button Selectors

The agent automatically tries multiple selectors for finding courses and join buttons, but you can add custom ones in the code if needed.

## Security

- **Credentials**: Stored in environment variables, not in configuration files
- **Session Management**: Automatic session timeout handling
- **Headless Mode**: Option to run without browser window
- **Logging**: Sensitive information is not logged

## Troubleshooting

### Common Issues

1. **Login Fails**
   - Check your LMS URL and credentials
   - Verify the selectors match your LMS HTML structure
   - Try running with `headless: false` to see the browser

2. **Class Not Found**
   - Ensure course codes match exactly in configuration
   - Check that courses are visible on the dashboard
   - Verify course schedule times and days

3. **WebDriver Issues**
   - Ensure Chrome/Chromium is installed
   - Check that ChromeDriver is accessible
   - Try running with different Chrome options

### Debug Mode

Enable detailed logging by setting the log level in config:

```yaml
logging:
  level: "debug"
  console_output: true
```

### Screenshots

The agent can take screenshots for debugging:

```rust
// In lms_automator.rs
automator.take_screenshot("debug.png").await?;
```

## Development

### Running Tests

```bash
cargo test
```

### Building for Release

```bash
cargo build --release
```

### Cross-Compilation

```bash
# For Windows
cargo build --target x86_64-pc-windows-gnu --release

# For macOS
cargo build --target x86_64-apple-darwin --release
```

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## Support

If you encounter issues:

1. Check the troubleshooting section
2. Enable debug logging
3. Create an issue with:
   - Your LMS platform
   - Configuration (without credentials)
   - Error logs
   - Screenshots if relevant
