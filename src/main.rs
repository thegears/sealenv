use clap::Parser;

use crate::cli::{App, Command};

mod cli;

fn main() {
    let cli = App::parse();

    match cli.command {
        Command::Setup => {}
        Command::Add { key, value } => {}
        Command::Run { exec } => {}
    }
}
