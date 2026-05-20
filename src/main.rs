mod commands;
mod manifest;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "droid",
    about = "Android development CLI",
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Check development environment for required tools and SDKs
    Doctor,
    /// Build the debug APK using Gradle
    Run,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Doctor => commands::doctor::run(),
        Commands::Run => commands::run::run(),
    }
}
