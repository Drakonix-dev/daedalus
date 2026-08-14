mod cli;
mod commands;

use crate::{
    cli::{Cli, Command},
    commands::{run, serve},
};

fn main() {
    let cli = Cli::from_args();

    match cli.command {
        Command::Run(args) => run(args),
        Command::Serve(args) => serve(args),
    }
}
