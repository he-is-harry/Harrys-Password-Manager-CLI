mod constants;
mod errors;
mod menu;
mod keyring;
mod storage;
mod cli;

use clap::Parser;

use crate::cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Delete) => {
            menu::delete_all_data();
        }
        None => {
            menu::run();
        }
    }
}
