mod args;
mod client;
mod listen;

pub use args::DiscordArgs;
use args::DiscordCommand;
use catfish_proto::discord::{NewThread, Reply};
use client::Client;

pub async fn run(args: DiscordArgs) -> anyhow::Result<()> {
    let client = Client::new(args.url, args.token)?;
    match args.command {
        DiscordCommand::Listen(args) => {
            let mut out = std::io::stdout().lock();
            listen::listen(&client, &args, listen::POLL_INTERVAL, &mut out).await
        }
        DiscordCommand::Reply(args) => {
            let reply = Reply {
                thread: args.thread.map(|thread| thread.to_string()),
                ping_role: args.ping_role.map(|role| role.to_string()),
                text: args.text,
            };
            let posted = client.reply(args.channel.get(), &reply).await?;
            println!("{}", serde_json::to_string(&posted)?);
            Ok(())
        }
        DiscordCommand::Thread(args) => {
            let (channel, message) = (args.channel.get(), args.message.get());
            let thread = NewThread { name: args.name };
            let opened = client.open_thread(channel, message, &thread).await?;
            println!("{}", serde_json::to_string(&opened)?);
            Ok(())
        }
    }
}
