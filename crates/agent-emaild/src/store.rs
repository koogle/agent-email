use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};
use std::sync::Mutex;
use tokio::sync::broadcast;

use agent_email_types::message::{Message, MessageStatus, Source};

pub struct Store {
    conn: Mutex<Connection>,
    notify: broadcast::Sender<Message>,
}

impl Store {
    pub fn open(path: &str) -> anyhow::Result<Self> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            if let Some(parent) = Path::new(path).parent() {
                std::fs::create_dir_all(parent)?;
            }
            Connection::open(path)?
        };

        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000;")?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS messages (
                id          TEXT PRIMARY KEY,
                source      TEXT NOT NULL,
                status      TEXT NOT NULL DEFAULT 'unread',
                sender      TEXT NOT NULL,
                recipient   TEXT NOT NULL,
                subject     TEXT,
                body        TEXT NOT NULL,
                timestamp   TEXT NOT NULL,
                channel     TEXT,
                thread_id   TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_messages_status ON messages(status);
            CREATE INDEX IF NOT EXISTS idx_messages_source ON messages(source);
            CREATE INDEX IF NOT EXISTS idx_messages_thread ON messages(thread_id);",
        )?;

        let (notify, _) = broadcast::channel(256);

        Ok(Self {
            conn: Mutex::new(conn),
            notify,
        })
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Message> {
        self.notify.subscribe()
    }

    pub fn insert(&self, message: Message) {
        let conn = self.conn.lock().unwrap();
        let source = match message.source {
            Source::Email => "email",
            Source::Irc => "irc",
        };
        let status = match message.status {
            MessageStatus::Unread => "unread",
            MessageStatus::Read => "read",
            MessageStatus::Archived => "archived",
        };
        conn.execute(
            "INSERT INTO messages (id, source, status, sender, recipient, subject, body, timestamp, channel, thread_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                message.id,
                source,
                status,
                message.from,
                message.to,
                message.subject,
                message.body,
                message.timestamp,
                message.channel,
                message.thread_id,
            ],
        )
        .unwrap();

        let _ = self.notify.send(message);
    }

    pub fn list(&self, source: Option<Source>, include_all: bool) -> Vec<Message> {
        let conn = self.conn.lock().unwrap();
        let mut sql = String::from(
            "SELECT id, source, status, sender, recipient, subject, body, timestamp, channel, thread_id FROM messages WHERE 1=1",
        );
        let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = vec![];

        if let Some(src) = source {
            sql.push_str(" AND source = ?");
            param_values.push(Box::new(match src {
                Source::Email => "email",
                Source::Irc => "irc",
            }));
        }

        if !include_all {
            sql.push_str(" AND status != 'archived'");
        }

        sql.push_str(" ORDER BY timestamp DESC");

        let mut stmt = conn.prepare(&sql).unwrap();
        let params_refs: Vec<&dyn rusqlite::types::ToSql> =
            param_values.iter().map(|p| p.as_ref()).collect();
        let rows = stmt
            .query_map(params_refs.as_slice(), |row| {
                Ok(row_to_message(row))
            })
            .unwrap();

        rows.filter_map(|r| r.ok()).collect()
    }

    pub fn get(&self, id: &str) -> Option<Message> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, source, status, sender, recipient, subject, body, timestamp, channel, thread_id FROM messages WHERE id = ?1",
            params![id],
            |row| Ok(row_to_message(row)),
        )
        .optional()
        .unwrap()
    }

    pub fn mark_read(&self, id: &str) -> bool {
        let conn = self.conn.lock().unwrap();
        let changed = conn
            .execute(
                "UPDATE messages SET status = 'read' WHERE id = ?1",
                params![id],
            )
            .unwrap();
        changed > 0
    }

    pub fn archive(&self, id: &str) -> bool {
        let conn = self.conn.lock().unwrap();
        let changed = conn
            .execute(
                "UPDATE messages SET status = 'archived' WHERE id = ?1",
                params![id],
            )
            .unwrap();
        changed > 0
    }

    pub fn unread_count(&self) -> u64 {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT COUNT(*) FROM messages WHERE status = 'unread'",
            [],
            |row| row.get::<_, u64>(0),
        )
        .unwrap()
    }
}

fn parse_source(s: &str) -> Source {
    match s {
        "irc" => Source::Irc,
        _ => Source::Email,
    }
}

fn parse_status(s: &str) -> MessageStatus {
    match s {
        "read" => MessageStatus::Read,
        "archived" => MessageStatus::Archived,
        _ => MessageStatus::Unread,
    }
}

fn row_to_message(row: &rusqlite::Row) -> Message {
    Message {
        id: row.get(0).unwrap(),
        source: parse_source(&row.get::<_, String>(1).unwrap()),
        status: parse_status(&row.get::<_, String>(2).unwrap()),
        from: row.get(3).unwrap(),
        to: row.get(4).unwrap(),
        subject: row.get(5).unwrap(),
        body: row.get(6).unwrap(),
        timestamp: row.get(7).unwrap(),
        channel: row.get(8).unwrap(),
        thread_id: row.get(9).unwrap(),
    }
}
