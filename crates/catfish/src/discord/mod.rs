mod args;
mod client;

pub use args::DiscordArgs;
use args::DiscordCommand;
use client::Client;

pub async fn run(args: DiscordArgs) -> anyhow::Result<()> {
    let client = Client::new(args.url, args.token)?;
    match args.command {
        DiscordCommand::Listen(args) => {
            // One page for now. Streaming comes next.
            for event in client.events(args.channel.get(), args.from_cursor).await? {
                println!("{}", serde_json::to_string(&event)?);
            }
            Ok(())
        }
        DiscordCommand::Reply(_) => anyhow::bail!("`discord reply` is not implemented yet"),
    }
}
