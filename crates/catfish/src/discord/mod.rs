mod args;

pub use args::DiscordArgs;
use args::DiscordCommand;

pub fn run(args: DiscordArgs) -> anyhow::Result<()> {
    match args.command {
        DiscordCommand::Listen(_) => anyhow::bail!("`discord listen` is not implemented yet"),
        DiscordCommand::Reply(_) => anyhow::bail!("`discord reply` is not implemented yet"),
    }
}
