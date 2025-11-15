use clap::{Parser, Subcommand};
use anyhow::Result;
use log::{info, error};
use std::sync::Arc;
use tokio::signal;
use class_attendance_agent::ClassAttendanceAgent;

#[derive(Parser)]
#[command(name = "attendance-agent")]
#[command(about = "Automated agent for logging into and joining online classes")]
#[command(version = env!("CARGO_PKG_VERSION"))]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the attendance agent
    Start {
        /// Run in headless mode (no browser window)
        #[arg(short, long)]
        headless: bool,
        
        /// Check interval in seconds
        #[arg(short, long, default_value = "30")]
        interval: u64,
        
        /// Minutes before class to join
        #[arg(short, long, default_value = "5")]
        join_before: u64,
    },
    
    /// Show current status
    Status,
    
    /// Test notifications
    TestNotifications,
    
    /// Force join a specific class
    Join {
        /// Course code to join
        course_code: String,
    },
    
    /// Leave current class
    Leave,
    
    /// Validate configuration
    Validate,
    
    /// Show upcoming classes
    Schedule,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Start { headless, interval, join_before } => {
            start_agent(headless, interval, join_before).await
        }
        Commands::Status => {
            show_status().await
        }
        Commands::TestNotifications => {
            test_notifications().await
        }
        Commands::Join { course_code } => {
            force_join_class(course_code).await
        }
        Commands::Leave => {
            leave_class().await
        }
        Commands::Validate => {
            validate_config().await
        }
        Commands::Schedule => {
            show_schedule().await
        }
    }
}

async fn start_agent(headless: bool, interval: u64, join_before: u64) -> Result<()> {
    info!("Starting attendance agent...");
    
    // Initialize agent
    let mut agent: ClassAttendanceAgent = ClassAttendanceAgent::new().await?;
    
    // Override config with CLI arguments if provided
    if headless {
        info!("Running in headless mode");
        // Note: In a real implementation, you'd modify the config
        // This is just for demonstration
    }
    
    // Setup graceful shutdown
    let agent = Arc::new(tokio::sync::Mutex::new(agent));
    let agent_clone = agent.clone();
    
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to setup CTRL-C handler");
        info!("Received CTRL-C signal");
    };
    
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to setup signal handler")
            .recv()
            .await;
        info!("Received terminate signal");
    };
    
    // Start the agent in the background
    let agent_task = tokio::spawn(async move {
        let mut agent = agent_clone.lock().await;
        if let Err(e) = agent.start().await {
            error!("Agent failed: {}", e);
        }
    });
    
    // Wait for shutdown signal
    tokio::select! {
        _ = ctrl_c => {
            info!("Shutting down due to CTRL-C...");
        }
        _ = terminate => {
            info!("Shutting down due to terminate signal...");
        }
    }
    
    // Graceful shutdown
    agent_task.abort();
    let mut agent = agent.lock().await;
    agent.shutdown().await?;
    
    info!("Agent shutdown complete");
    Ok(())
}

async fn show_status() -> Result<()> {
    let agent: ClassAttendanceAgent = ClassAttendanceAgent::new().await?;
    let status = agent.get_status();
    
    println!("=== Attendance Agent Status ===");
    println!("Current Time: {}", status.current_time.format("%Y-%m-%d %H:%M:%S"));
    println!("Next Class: {:?}", status.next_class);
    println!("Current Classes: {:?}", status.current_classes);
    println!("Upcoming Today: {:?}", status.upcoming_today);
    println!("Total Classes Today: {}", status.total_classes_today);
    println!("Joined Classes Today: {}", status.joined_classes_today);
    println!("Status: {}", 
        if status.is_free() { "Free" } else { "In Class" }
    );
    println!("Has Classes Today: {}", status.has_classes_today());
    println!("All Classes Joined: {}", status.all_classes_joined_today());
    
    Ok(())
}

async fn test_notifications() -> Result<()> {
    let agent: ClassAttendanceAgent = ClassAttendanceAgent::new().await?;
    info!("Testing notification systems...");
    
    agent.test_notifications().await?;
    info!("Notification tests completed successfully");
    
    Ok(())
}

async fn force_join_class(course_code: String) -> Result<()> {
    let mut agent: ClassAttendanceAgent = ClassAttendanceAgent::new().await?;
    info!("Force joining class: {}", course_code);
    
    match agent.force_join_class(&course_code).await {
        Ok(()) => {
            info!("Successfully joined class: {}", course_code);
            println!("✅ Successfully joined class: {}", course_code);
        }
        Err(e) => {
            error!("Failed to join class {}: {}", course_code, e);
            println!("❌ Failed to join class {}: {}", course_code, e);
        }
    }
    
    agent.shutdown().await?;
    Ok(())
}

async fn leave_class() -> Result<()> {
    let mut agent: ClassAttendanceAgent = ClassAttendanceAgent::new().await?;
    info!("Leaving current class...");
    
    match agent.leave_current_class().await {
        Ok(()) => {
            info!("Successfully left class");
            println!("✅ Successfully left current class");
        }
        Err(e) => {
            error!("Failed to leave class: {}", e);
            println!("❌ Failed to leave class: {}", e);
        }
    }
    
    agent.shutdown().await?;
    Ok(())
}

async fn validate_config() -> Result<()> {
    info!("Validating configuration...");
    
    match ClassAttendanceAgent::new().await {
        Ok(_) => {
            println!("✅ Configuration is valid");
            info!("Configuration validation passed");
        }
        Err(e) => {
            println!("❌ Configuration validation failed: {}", e);
            error!("Configuration validation failed: {}", e);
            return Err(e);
        }
    }
    
    Ok(())
}

async fn show_schedule() -> Result<()> {
    let agent: ClassAttendanceAgent = ClassAttendanceAgent::new().await?;
    let status = agent.get_status();
    
    println!("=== Class Schedule ===");
    println!("Current Time: {}", status.current_time.format("%Y-%m-%d %H:%M:%S"));
    
    if let Some(ref next_class) = status.next_class {
        println!("Next Class: {}", next_class);
    } else {
        println!("No upcoming classes scheduled");
    }
    
    if !status.current_classes.is_empty() {
        println!("Currently in: {}", status.current_classes.join(", "));
    }
    
    if !status.upcoming_today.is_empty() {
        println!("Upcoming Today:");
        for class in &status.upcoming_today {
            println!("  - {}", class);
        }
    }
    
    if status.has_classes_today() {
        println!("Today's Progress: {}/{} classes joined", 
            status.joined_classes_today, status.total_classes_today);
    } else {
        println!("No classes scheduled for today");
    }
    
    Ok(())
}
