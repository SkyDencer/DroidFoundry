//! DroidFoundry CLI — automation and advanced-user command interface.
//!
//! All commands share the same Core contracts as the MCP server and
//! Tauri desktop app. No domain logic is duplicated here.

use clap::{Parser, Subcommand};
use serde::Serialize;
use std::process::ExitCode;

mod commands;

/// DroidFoundry — Android Emulator Management and Automation CLI
#[derive(Parser)]
#[command(name = "droidfoundry")]
#[command(about = "Unified Android development, emulator management, and automation CLI")]
pub struct Cli {
    /// Output machine-readable JSON (for agents and scripts)
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Diagnose the local development environment
    Doctor,
    /// Inspect the Android SDK and toolchain
    #[command(subcommand)]
    Environment(EnvCommand),
    /// Device management
    #[command(subcommand)]
    Devices(DeviceCommand),
    /// Emulator management
    #[command(subcommand)]
    Emulators(EmulatorCommand),
    /// Application management
    #[command(subcommand)]
    Apps(AppCommand),
    /// Automation providers
    #[command(subcommand)]
    Automation(AutomationCommand),
    /// Maestro E2E test engine
    #[command(subcommand)]
    Maestro(MaestroCommand),
    /// Logcat and diagnostics
    #[command(subcommand)]
    Logs(LogCommand),
    /// Job management
    #[command(subcommand)]
    Jobs(JobCommand),
    /// MCP server status
    #[command(subcommand)]
    Mcp(McpCommand),
}

// Sub-command enums
#[derive(Subcommand)]
pub enum EnvCommand {
    /// Full environment inspection
    Inspect,
    /// Check for missing dependencies
    Check,
}

#[derive(Subcommand)]
pub enum DeviceCommand {
    /// List connected devices
    List,
    /// Get details for a specific device
    Info {
        /// ADB serial
        serial: String,
    },
}

#[derive(Subcommand)]
pub enum EmulatorCommand {
    /// List available AVDs
    List,
    /// Start an emulator
    Start {
        /// AVD name
        avd: String,
        /// Run headless (no window)
        #[arg(long, default_value = "true")]
        headless: bool,
    },
    /// Stop a running emulator
    Stop {
        /// ADB serial to stop
        serial: String,
    },
    /// Create a new AVD
    Create {
        /// AVD name
        name: String,
        /// System image package
        image: String,
    },
}

#[derive(Subcommand)]
pub enum AppCommand {
    /// List installed packages
    List {
        /// ADB serial
        serial: String,
    },
    /// Install an APK
    Install {
        /// ADB serial
        serial: String,
        /// Path to the APK file
        apk: String,
    },
    /// Launch an application
    Launch {
        /// ADB serial
        serial: String,
        /// Package name to launch
        package: String,
    },
}

#[derive(Subcommand)]
pub enum AutomationCommand {
    /// List available automation providers
    Providers,
    /// Observe the current UI state
    Observe {
        /// ADB serial
        serial: String,
    },
}

#[derive(Subcommand)]
pub enum MaestroCommand {
    /// List discovered flow files
    List {
        /// Directory to search for flows
        #[arg(long)]
        dir: Option<String>,
    },
    /// Run a Maestro flow
    Run {
        /// Path to the YAML flow file
        flow: String,
        /// Target device serial
        #[arg(long)]
        device: Option<String>,
        /// Timeout in seconds
        #[arg(long, default_value = "300")]
        timeout: u64,
    },
}

#[derive(Subcommand)]
pub enum LogCommand {
    /// Read recent logcat output
    Read {
        /// ADB serial
        serial: String,
        /// Number of lines to fetch
        #[arg(long, default_value = "100")]
        lines: usize,
    },
    /// Collect a diagnostic bundle
    Collect {
        /// ADB serial
        serial: String,
        /// Include logcat in the bundle
        #[arg(long, default_value = "true")]
        logcat: bool,
    },
}

#[derive(Subcommand)]
pub enum JobCommand {
    /// List recent jobs
    List {
        /// Filter by state
        #[arg(long)]
        status: Option<String>,
        /// Max results
        #[arg(long, default_value = "20")]
        limit: usize,
    },
    /// Inspect a specific job
    Inspect {
        /// Job ID
        id: String,
    },
    /// Cancel a job
    Cancel {
        /// Job ID
        id: String,
    },
}

#[derive(Subcommand)]
pub enum McpCommand {
    /// Check MCP server status
    Status,
    /// Print the MCP configuration block
    Config,
}

/// Format the result as JSON or human-readable text.
#[derive(Serialize)]
pub struct Output<T> {
    pub data: T,
}

impl Cli {
    pub async fn run(&self) -> ExitCode {
        match &self.command {
            Commands::Doctor => commands::doctor::run(self.json),
            Commands::Environment(command) => commands::environment::run(command, self.json),
            Commands::Devices(command) => commands::devices::run(command, self.json),
            Commands::Emulators(command) => commands::emulators::run(command, self.json),
            Commands::Apps(command) => commands::apps::run(command, self.json),
            Commands::Automation(command) => commands::automation::run(command, self.json),
            Commands::Maestro(command) => commands::maestro::run(command, self.json),
            Commands::Logs(command) => commands::logs::run(command, self.json),
            Commands::Jobs(command) => commands::jobs::run(command, self.json),
            Commands::Mcp(command) => commands::mcp::run(command, self.json),
        }
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    std::process::exit(if cli.run().await == std::process::ExitCode::SUCCESS {
        0
    } else {
        1
    });
}
