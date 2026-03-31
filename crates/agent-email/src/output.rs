use agent_email_types::api::{InboxResponse, OkResponse, SendResponse, StatusResponse};
use agent_email_types::message::Message;
use comfy_table::{Cell, Table};

pub fn print_send_response(resp: &SendResponse, json: bool) {
    if json {
        println!("{}", serde_json::to_string_pretty(resp).unwrap());
    } else {
        println!("Message queued (id: {})", resp.id);
    }
}

pub fn print_inbox(resp: &InboxResponse, json: bool) {
    if json {
        println!("{}", serde_json::to_string_pretty(resp).unwrap());
        return;
    }

    if resp.messages.is_empty() {
        println!("Inbox is empty.");
        return;
    }

    let mut table = Table::new();
    table.set_header(vec!["ID", "Source", "From", "Subject", "Status", "Time"]);

    for msg in &resp.messages {
        let id_short = if msg.id.len() > 8 {
            &msg.id[..8]
        } else {
            &msg.id
        };
        table.add_row(vec![
            Cell::new(id_short),
            Cell::new(format!("{:?}", msg.source)),
            Cell::new(&msg.from),
            Cell::new(msg.subject.as_deref().unwrap_or("-")),
            Cell::new(format!("{:?}", msg.status)),
            Cell::new(&msg.timestamp),
        ]);
    }

    println!("{table}");
}

pub fn print_message(msg: &Message, json: bool) {
    if json {
        println!("{}", serde_json::to_string_pretty(msg).unwrap());
        return;
    }

    println!("ID:      {}", msg.id);
    println!("Source:  {:?}", msg.source);
    println!("From:    {}", msg.from);
    println!("To:      {}", msg.to);
    if let Some(ref subj) = msg.subject {
        println!("Subject: {}", subj);
    }
    if let Some(ref ch) = msg.channel {
        println!("Channel: {}", ch);
    }
    println!("Time:    {}", msg.timestamp);
    println!("Status:  {:?}", msg.status);
    println!("---");
    println!("{}", msg.body);
}

pub fn print_ok(resp: &OkResponse, json: bool) {
    if json {
        println!("{}", serde_json::to_string_pretty(resp).unwrap());
    } else {
        println!("OK");
    }
}

pub fn print_status(resp: &StatusResponse, json: bool) {
    if json {
        println!("{}", serde_json::to_string_pretty(resp).unwrap());
        return;
    }

    println!("Email connected: {}", resp.email_connected);
    println!("Unread messages: {}", resp.inbox_unread);

    if resp.irc_connections.is_empty() {
        println!("IRC: no connections");
    } else {
        for conn in &resp.irc_connections {
            println!(
                "IRC: {} (nick: {}, connected: {}, channels: {})",
                conn.server,
                conn.nick,
                conn.connected,
                conn.channels.join(", ")
            );
        }
    }
}
