use tokio::io::AsyncBufReadExt;

use crate::client::Client;
use agent_email_types::message::Message;

/// Stream new messages via SSE. Prints each message as a JSON line to stdout,
/// making it easy for an agent loop to read line-by-line.
pub async fn watch(client: &Client, json: bool) -> anyhow::Result<()> {
    let stream = client.sse("/v1/watch").await?;

    let mut lines = stream.lines();
    let mut event_data: Option<String> = None;

    loop {
        let line: String = match lines.next_line().await? {
            Some(l) => l,
            None => break,
        };

        // SSE format: "event: message\ndata: {...}\n\n"
        if line.starts_with("data: ") {
            event_data = Some(line[6..].to_string());
        } else if line.is_empty() {
            // End of event
            if let Some(ref data) = event_data {
                if data == "ping" {
                    event_data = None;
                    continue;
                }
                if json {
                    println!("{}", data);
                } else {
                    match serde_json::from_str::<Message>(data) {
                        Ok(msg) => {
                            let source = format!("{:?}", msg.source).to_lowercase();
                            let subject = msg
                                .subject
                                .as_deref()
                                .unwrap_or("-");
                            println!(
                                "[{}] {} from {} | {} | {}",
                                msg.timestamp, source, msg.from, subject,
                                msg.body.chars().take(120).collect::<String>()
                            );
                        }
                        Err(e) => {
                            eprintln!("Failed to parse event: {}", e);
                        }
                    }
                }
                event_data = None;
            }
        }
    }

    Ok(())
}

/// One-shot poll: check inbox for unread messages, print them, and exit.
/// Intended for agent loops that prefer polling over streaming.
pub async fn poll(client: &Client, json: bool) -> anyhow::Result<()> {
    let resp = client.get("/v1/inbox?source=email").await?;
    let inbox: agent_email_types::api::InboxResponse = serde_json::from_str(&resp)?;

    let unread: Vec<_> = inbox
        .messages
        .iter()
        .filter(|m| m.status == agent_email_types::message::MessageStatus::Unread)
        .collect();

    if unread.is_empty() {
        if !json {
            println!("No new messages.");
        } else {
            println!("[]");
        }
        return Ok(());
    }

    // Fetch full messages
    let mut full_messages = Vec::new();
    for summary in &unread {
        let resp = client.get(&format!("/v1/inbox/{}", summary.id)).await?;
        let msg_resp: agent_email_types::api::MessageResponse = serde_json::from_str(&resp)?;
        full_messages.push(msg_resp.message);
    }

    if json {
        println!("{}", serde_json::to_string(&full_messages)?);
    } else {
        for msg in &full_messages {
            let subject = msg.subject.as_deref().unwrap_or("-");
            println!("---");
            println!("ID:      {}", msg.id);
            println!("From:    {}", msg.from);
            println!("Subject: {}", subject);
            println!("Time:    {}", msg.timestamp);
            println!();
            println!("{}", msg.body);
        }
    }

    Ok(())
}
