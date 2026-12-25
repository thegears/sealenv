use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct App {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Setup,
    Run {
        #[arg(last = true, required = true)]
        exec: Vec<String>,
    },
    Add {
        key: String,
        value: String,
    },
}
