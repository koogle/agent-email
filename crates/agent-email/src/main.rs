mod client;
mod commands;
mod output;

use clap::{Parser, Subcommand};

use agent_email_types::message::Source;

#[derive(Parser)]
#[command(name = "agent-email", about = "CLI for agent email/IRC communication")]
struct Cli {
    /// Path to the daemon Unix socket
    #[arg(long, global = true)]
    socket: Option<String>,

    /// Output as JSON instead of human-readable table
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Send an email or IRC message
    Send {
        /// Recipient address or IRC nick/channel
        #[arg(long)]
        to: String,

        /// Email subject (ignored for IRC)
        #[arg(long)]
        subject: Option<String>,

        /// Message body
        #[arg(long)]
        body: String,

        /// Send via IRC instead of email
        #[arg(long)]
        irc: bool,
    },

    /// View and manage inbox
    Inbox {
        /// Show a specific message by ID
        id: Option<String>,

        /// Include archived messages
        #[arg(long)]
        all: bool,

        /// Filter by source: email or irc
        #[arg(long)]
        source: Option<String>,

        /// Mark message as read
        #[arg(long)]
        mark_read: Option<String>,

        /// Archive a message
        #[arg(long)]
        archive: bool,
    },

    /// Reply to a message
    Reply {
        /// ID of the message to reply to
        #[arg(long)]
        to: String,

        /// Reply body
        #[arg(long)]
        body: String,
    },

    /// Show daemon connection status
    Status,

    /// Watch for new messages in real-time (SSE stream)
    Watch,

    /// One-shot poll for unread messages then exit (agent loop friendly)
    Poll,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let socket_path = cli.socket.unwrap_or_else(|| {
        if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
            format!("{}/agent-email/agent-emaild.sock", runtime_dir)
        } else {
            "/tmp/agent-email/agent-emaild.sock".to_string()
        }
    });

    let client = client::Client::new(socket_path);

    match cli.command {
        Commands::Send {
            to,
            subject,
            body,
            irc,
        } => {
            let channel = if irc { Source::Irc } else { Source::Email };
            let resp = commands::send::send(&client, channel, to, subject, body).await?;
            output::print_send_response(&resp, cli.json);
        }
        Commands::Inbox {
            id,
            all,
            source,
            mark_read,
            archive,
        } => {
            if let Some(ref mark_id) = mark_read {
                let resp = commands::inbox::mark_read(&client, mark_id).await?;
                output::print_ok(&resp, cli.json);
            } else if let Some(ref msg_id) = id {
                if archive {
                    let resp = commands::inbox::archive(&client, msg_id).await?;
                    output::print_ok(&resp, cli.json);
                } else {
                    let resp = commands::inbox::get(&client, msg_id).await?;
                    output::print_message(&resp.message, cli.json);
                }
            } else {
                let source = source.map(|s| match s.as_str() {
                    "irc" => Source::Irc,
                    _ => Source::Email,
                });
                let resp = commands::inbox::list(&client, source, all).await?;
                output::print_inbox(&resp, cli.json);
            }
        }
        Commands::Reply { to, body } => {
            let resp = commands::send::reply(&client, to, body).await?;
            output::print_send_response(&resp, cli.json);
        }
        Commands::Status => {
            let resp = commands::status::status(&client).await?;
            output::print_status(&resp, cli.json);
        }
        Commands::Watch => {
            commands::watch::watch(&client, cli.json).await?;
        }
        Commands::Poll => {
            commands::watch::poll(&client, cli.json).await?;
        }
    }

    Ok(())
}
