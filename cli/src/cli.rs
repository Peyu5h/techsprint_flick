use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "flick-cli")]
#[command(version = "1.0")]
#[command(about = "A CLI tool to interact with Flick API", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Create {
        #[arg(help = "Title of the flick")]
        title: String,

        #[arg(
            short,
            long,
            default_value = "never",
            help = "Expiry of the flick (options: never, 12 hours, 24 hours)"
        )]
        expiry: Option<String>,

        #[arg(help = "List of files to upload")]
        files: Vec<String>,
    },

    Help,
}
