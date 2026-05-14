mod auth;
mod cli;
mod credential;
mod extract;
mod provider;
mod search;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Command};

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Auth(command) => auth::handle(command),
        Command::Provider(command) => provider::handle(command),
        Command::Search(args) => search::handle(args),
        Command::Extract(args) => extract::handle(args),
    }
}
