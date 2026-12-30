use std::num::NonZeroU64;

use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub struct DiscordArgs {
    #[command(subcommand)]
    pub command: DiscordCommand,
}

#[derive(Debug, Subcommand)]
pub enum DiscordCommand {
    /// Stream a channel and all of its threads as JSON lines.
    Listen(ListenArgs),
    /// Post a message to a channel or one of its threads.
    Reply(ReplyArgs),
}

#[derive(Debug, Args)]
pub struct ListenArgs {
    /// Discord channel ID.
    pub channel: NonZeroU64,
    /// Resume after this cursor. Starts from the first stored event if omitted.
    #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(i64).range(0..))]
    pub from_cursor: i64,
}

#[derive(Debug, Args)]
pub struct ReplyArgs {
    /// Discord channel ID.
    pub channel: NonZeroU64,
    /// Thread ID, as shown in the `listen` output.
    #[arg(long)]
    pub thread: Option<NonZeroU64>,
    /// Message text.
    pub text: String,
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;
