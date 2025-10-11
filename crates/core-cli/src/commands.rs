//! CLI Commands
//!
//! This module defines all the CLI commands available in the core-cli tool.

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "core-web")]
#[command(about = "Core Web Platform Management CLI", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Start the core-web server
    Start {
        /// Configuration file path
        #[arg(short, long)]
        config: Option<String>,
        
        /// Port to run the server on
        #[arg(short, long)]
        port: Option<u16>,
    },
    
    /// Stop the core-web server
    Stop {
        /// Server PID
        #[arg(short, long)]
        pid: Option<u32>,
    },
    
    /// Restart the core-web server
    Restart {
        /// Configuration file path
        #[arg(short, long)]
        config: Option<String>,
    },
    
    /// Check server status
    Status,
    
    /// Manage configuration
    Config {
        #[command(subcommand)]
        subcommand: ConfigCommands,
    },
    
    /// Database operations
    Db {
        #[command(subcommand)]
        subcommand: DbCommands,
    },
    
    /// Monitoring and diagnostics
    Monitor {
        #[command(subcommand)]
        subcommand: MonitorCommands,
    },
    
    /// Plugin management
    Plugins {
        #[command(subcommand)]
        subcommand: PluginCommands,
    },
    
    /// SDK generation
    Sdk {
        #[command(subcommand)]
        subcommand: SdkCommands,
    },
    
    /// Run health checks
    Health,
    
    /// View logs
    Logs {
        /// Number of lines to show
        #[arg(short, long, default_value = "100")]
        lines: u32,
        
        /// Follow log output
        #[arg(short, long)]
        follow: bool,
    },
}

#[derive(Subcommand)]
pub enum ConfigCommands {
    /// View current configuration
    Show,
    
    /// Validate configuration file
    Validate {
        /// Configuration file path
        #[arg(short, long)]
        config: String,
    },
    
    /// Generate default configuration
    Generate {
        /// Output file path
        #[arg(short, long)]
        output: String,
    },
}

#[derive(Subcommand)]
pub enum DbCommands {
    /// Run database migrations
    Migrate {
        /// Migration direction (up/down)
        #[arg(short, long)]
        direction: String,
    },
    
    /// Seed database with initial data
    Seed {
        /// Seed file path
        #[arg(short, long)]
        file: String,
    },
    
    /// Backup database
    Backup {
        /// Backup file path
        #[arg(short, long)]
        file: String,
    },
    
    /// Restore database from backup
    Restore {
        /// Backup file path
        #[arg(short, long)]
        file: String,
    },
}

#[derive(Subcommand)]
pub enum MonitorCommands {
    /// View server metrics
    Metrics,
    
    /// View active connections
    Connections,
    
    /// View system resource usage
    Resources,
}

#[derive(Subcommand)]
pub enum PluginCommands {
    /// List installed plugins
    List,
    
    /// Install a new plugin
    Install {
        /// Plugin name or path
        plugin: String,
    },
    
    /// Uninstall a plugin
    Uninstall {
        /// Plugin name
        plugin: String,
    },
    
    /// Enable a plugin
    Enable {
        /// Plugin name
        plugin: String,
    },
    
    /// Disable a plugin
    Disable {
        /// Plugin name
        plugin: String,
    },
}

#[derive(Subcommand)]
pub enum SdkCommands {
    /// Generate REST client SDK
    Rest {
        /// Output directory
        #[arg(short, long)]
        output: String,
        
        /// Language for SDK generation
        #[arg(short, long, default_value = "typescript")]
        language: String,
    },
    
    /// Generate gRPC client SDK
    Grpc {
        /// Output directory
        #[arg(short, long)]
        output: String,
        
        /// Language for SDK generation
        #[arg(short, long, default_value = "typescript")]
        language: String,
    },
    
    /// Generate mobile SDK
    Mobile {
        /// Platform (ios/android)
        #[arg(short, long)]
        platform: String,
        
        /// Output directory
        #[arg(short, long)]
        output: String,
    },
}