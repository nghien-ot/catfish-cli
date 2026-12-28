mod args;
mod client;
mod listen;

pub use args::DiscordArgs;
use args::DiscordCommand;
use client::Client;

pub async fn run(args: DiscordArgs) -> anyhow::Result<()> {
    let client = Client::new(args.url, args.token)?;
    match args.command {
        DiscordCommand::Listen(args) => {
            let mut out = std::io::stdout().lock();
            listen::listen(&client, &args, listen::POLL_INTERVAL, &mut out).await
        }
        DiscordCommand::Reply(_) => anyhow::bail!("`discord reply` is not implemented yet"),
    }
}
