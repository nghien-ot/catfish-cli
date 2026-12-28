use clap::Parser;

use super::DiscordCommand;
use crate::cli::{Cli, Command};

fn parse(args: &[&str]) -> Result<DiscordCommand, clap::Error> {
    let argv = [
        "catfish",
        "discord",
        "--url",
        "http://localhost",
        "--token",
        "t",
    ]
    .iter()
    .chain(args);
    Cli::try_parse_from(argv).map(|cli| match cli.command {
        Command::Discord(discord) => discord.command,
    })
}

#[test]
fn listen_starts_from_the_beginning_by_default() {
    let Ok(DiscordCommand::Listen(args)) = parse(&["listen", "123"]) else {
        panic!("expected listen");
    };
    assert_eq!((args.channel.get(), args.from_cursor), (123, 0));
}

#[test]
fn listen_accepts_a_cursor() {
    let Ok(DiscordCommand::Listen(args)) = parse(&["listen", "123", "--from-cursor", "42"]) else {
        panic!("expected listen");
    };
    assert_eq!(args.from_cursor, 42);
}

#[test]
fn listen_rejects_bad_input() {
    assert!(parse(&["listen", "general"]).is_err());
    assert!(parse(&["listen", "0"]).is_err());
    assert!(parse(&["listen", "123", "--from-cursor=-1"]).is_err());
}

#[test]
fn reply_thread_is_optional() {
    let Ok(DiscordCommand::Reply(args)) = parse(&["reply", "123", "--thread", "456", "hi"]) else {
        panic!("expected reply");
    };
    assert_eq!(args.thread.map(|id| id.get()), Some(456));
    assert_eq!(args.text, "hi");
    assert!(parse(&["reply", "123", "hi"]).is_ok());
}
