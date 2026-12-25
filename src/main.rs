mod cli;
mod commands;
mod crypto;
mod db;

use std::env;

use clap::Parser;

use crate::{
    cli::{App, Command},
    commands::{handle_add, handle_run, handle_setup},
};

fn main() -> color_eyre::eyre::Result<()> {
    color_eyre::install()?;

    let cli = App::parse();

    match cli.command {
        Command::Setup => handle_setup(),
        Command::Add { key, value } => handle_add(&key, &value),
        Command::Run { exec } => handle_run(&exec),
    }
}

#[must_use]
pub fn get_current_project() -> String {
    env::current_dir()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "default".to_string())
}
