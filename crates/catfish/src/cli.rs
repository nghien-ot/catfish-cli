use clap::{Parser, Subcommand};

use crate::discord::DiscordArgs;

/// Tools for agents, one subcommand per integration.
#[derive(Debug, Parser)]
#[command(name = "catfish", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Listen and reply to Discord channels.
    Discord(DiscordArgs),
}
