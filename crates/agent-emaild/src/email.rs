use std::sync::Arc;

use agent_email_types::config::EmailConfig;
use agent_email_types::message::{Message, MessageStatus, Source};
use async_imap::extensions::idle::IdleResponse;
use futures::StreamExt;
use tracing::{error, info, warn};

use crate::store::Store;

type ImapSession = async_imap::Session<async_native_tls::TlsStream<async_std::net::TcpStream>>;

/// Resolve the email password by running the configured shell command.
fn resolve_password(password_command: &str) -> anyhow::Result<String> {
    let output = std::process::Command::new("sh")
        .arg("-c")
        .arg(password_command)
        .output()?;
    if !output.status.success() {
        anyhow::bail!(
            "password_command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

/// Connect to the IMAP server and return an authenticated session.
async fn connect(config: &EmailConfig, password: &str) -> anyhow::Result<ImapSession> {
    let tls = async_native_tls::TlsConnector::new();
    let addr = format!("{}:{}", config.imap_host, config.imap_port);
    let tcp = async_std::net::TcpStream::connect(&addr).await?;
    let tls_stream = tls.connect(&config.imap_host, tcp).await?;
    let client = async_imap::Client::new(tls_stream);
    let session = client
        .login(&config.username, password)
        .await
        .map_err(|e| anyhow::anyhow!("IMAP login failed: {}", e.0))?;
    Ok(session)
}

/// Long-running task: watches INBOX via IMAP IDLE, fetches new messages,
/// inserts them into the store. Reconnects on error.
pub async fn imap_watch(config: EmailConfig, store: Arc<Store>) -> anyhow::Result<()> {
    let password = resolve_password(&config.password_command)?;

    loop {
        match watch_loop(&config, &password, &store).await {
            Ok(()) => {
                info!("IMAP watch loop exited cleanly, restarting...");
            }
            Err(e) => {
                error!("IMAP watch loop error: {}, reconnecting in 10s...", e);
                tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            }
        }
    }
}

async fn watch_loop(
    config: &EmailConfig,
    password: &str,
    store: &Arc<Store>,
) -> anyhow::Result<()> {
    let mut session = connect(config, password).await?;
    info!("IMAP connected to {}", config.imap_host);

    session.select("INBOX").await?;

    // Initial fetch of unseen messages
    fetch_unseen(&mut session, store).await?;

    // Enter IDLE loop
    loop {
        let mut idle = session.idle();
        idle.init().await?;

        let (idle_wait, _stop) = idle
            .wait_with_timeout(std::time::Duration::from_secs(300));
        let response = idle_wait.await?;

        // Take back the session from idle handle
        session = idle.done().await?;

        match response {
            IdleResponse::NewData(_) => {
                info!("IMAP: new data, fetching unseen messages");
                fetch_unseen(&mut session, store).await?;
            }
            IdleResponse::Timeout => {
                // Periodic keepalive - just re-enter IDLE
            }
            IdleResponse::ManualInterrupt => {
                info!("IMAP idle interrupted, exiting watch loop");
                break;
            }
        }
    }

    session.logout().await?;
    Ok(())
}

async fn fetch_unseen(session: &mut ImapSession, store: &Arc<Store>) -> anyhow::Result<()> {
    // Search for unseen messages
    let uids = session.uid_search("UNSEEN").await?;
    if uids.is_empty() {
        return Ok(());
    }

    let uid_list: String = uids
        .iter()
        .map(|u| u.to_string())
        .collect::<Vec<_>>()
        .join(",");

    info!("IMAP: fetching {} unseen messages", uids.len());

    let messages = session
        .uid_fetch(&uid_list, "(UID RFC822 ENVELOPE)")
        .await?;

    let mut messages = messages;
    while let Some(fetch) = messages.next().await {
        let fetch = fetch?;
        let uid = match fetch.uid {
            Some(uid) => uid,
            None => continue,
        };

        let body_raw = match fetch.body() {
            Some(b) => b,
            None => {
                warn!("IMAP: message UID {} has no body, skipping", uid);
                continue;
            }
        };

        let parsed = match mail_parser::MessageParser::default().parse(body_raw) {
            Some(m) => m,
            None => {
                warn!("IMAP: failed to parse message UID {}", uid);
                continue;
            }
        };

        let from = parsed
            .from()
            .and_then(|addrs| addrs.first())
            .map(|a| {
                a.address()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| a.name().unwrap_or("unknown").to_string())
            })
            .unwrap_or_else(|| "unknown".to_string());

        let to = parsed
            .to()
            .and_then(|addrs| addrs.first())
            .map(|a| a.address().unwrap_or("").to_string())
            .unwrap_or_default();

        let subject = parsed.subject().map(|s| s.to_string());
        let body_text = parsed
            .body_text(0)
            .map(|s| s.to_string())
            .unwrap_or_default();

        let message_id = parsed
            .message_id()
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("imap-uid-{}", uid));

        let thread_id = parsed.in_reply_to().as_text().map(|s| s.to_string());

        let timestamp = parsed
            .date()
            .map(|d| d.to_rfc3339())
            .unwrap_or_else(|| chrono::Utc::now().to_rfc3339());

        let msg = Message {
            id: message_id,
            source: Source::Email,
            status: MessageStatus::Unread,
            from,
            to,
            subject,
            body: body_text,
            timestamp,
            channel: None,
            thread_id,
        };

        store.insert(msg);
    }
    drop(messages);

    // Mark fetched messages as seen on the server
    let store_stream = session.uid_store(&uid_list, "+FLAGS (\\Seen)").await?;
    // Consume the stream to ensure the command completes
    let _: Vec<_> = store_stream.collect().await;

    Ok(())
}
