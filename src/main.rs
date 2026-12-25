mod cli;
mod commands;
mod crypto;

use clap::Parser;

use crate::{
    cli::{App, Command},
    commands::{handle_add, handle_run, handle_setup},
};

fn main() {
    let cli = App::parse();

    match cli.command {
        Command::Setup => handle_setup(),
        Command::Add { key, value } => handle_add(&key, &value),
        Command::Run { exec } => handle_run(&exec),
    }
}
