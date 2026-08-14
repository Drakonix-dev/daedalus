use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "daedalus", version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

impl Cli {
    pub(crate) fn from_args() -> Self {
        Self::parse()
    }
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    Run(RunArgs),
    Serve(ServeArgs),
}

#[derive(Debug, Args)]
pub(crate) struct RunArgs {
    pub(crate) prompt: String,
}

#[derive(Debug, Args)]
pub(crate) struct ServeArgs {
    #[arg(short, long, default_value_t = 8080)]
    pub(crate) port: u16,
}
