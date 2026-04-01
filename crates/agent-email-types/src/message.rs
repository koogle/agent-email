use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Email,
    Irc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageStatus {
    Unread,
    Read,
    Archived,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub source: Source,
    pub status: MessageStatus,
    pub from: String,
    pub to: String,
    pub subject: Option<String>,
    pub body: String,
    pub timestamp: String,
    /// IRC channel name, if applicable
    pub channel: Option<String>,
    /// Thread ID for conversation tracking (e.g. email In-Reply-To chain)
    pub thread_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageSummary {
    pub id: String,
    pub source: Source,
    pub status: MessageStatus,
    pub from: String,
    pub subject: Option<String>,
    pub timestamp: String,
    pub channel: Option<String>,
}

impl From<&Message> for MessageSummary {
    fn from(msg: &Message) -> Self {
        Self {
            id: msg.id.clone(),
            source: msg.source,
            status: msg.status,
            from: msg.from.clone(),
            subject: msg.subject.clone(),
            timestamp: msg.timestamp.clone(),
            channel: msg.channel.clone(),
        }
    }
}
