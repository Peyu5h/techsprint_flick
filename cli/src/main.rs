mod api;
mod cli;
mod languages;
mod models;

use clap::Parser;
use cli::{Cli, Commands};
use tokio;

#[tokio::main]
async fn main() {
    let args = Cli::parse();

    match args.command {
        Commands::Create {
            title,
            expiry,
            files,
        } => {
            let expiry = expiry.unwrap_or("never".to_string()); // Default
            let flick_link = api::create_flick(&title, &expiry, &files).await;
            match flick_link {
                Some(link) => println!("Your flick link: {}", link),
                None => eprintln!("Failed to create flick"),
            }
        }
        Commands::Help => {
            print_help();
        }
    }
}

fn print_help() {
    println!("\nUsage Example for flick-cli:\n");
    println!("flick-cli create \"Example File\" -e \"12 hours\" file1.txt file2.rs");
    println!("\nThis will upload the files 'file1.txt' and 'file2.rs' with a 12-hour expiry time.");
    println!("\nCommands:");
    println!("\n  create: Create a new flick with multiple code files");
    println!(
        "    -e, --expiry <value>   Set the expiry time (options: 'never', '12 hours', '24 hours')"
    );
    println!("    <file>...               List of files to upload");

    println!("\nHelp Options:");
    println!("  --h, --help   Display this help information");
    println!("\nFor more details on a command, use 'flick-cli <command> --help'.");
}
