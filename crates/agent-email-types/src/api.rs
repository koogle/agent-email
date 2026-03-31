use serde::{Deserialize, Serialize};

use crate::message::{Message, MessageSummary, Source};

// --- Send ---

#[derive(Debug, Serialize, Deserialize)]
pub struct SendRequest {
    pub channel: Source,
    pub to: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    pub body: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SendResponse {
    pub id: String,
    pub status: String,
}

// --- Inbox ---

#[derive(Debug, Serialize, Deserialize)]
pub struct InboxQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    #[serde(default)]
    pub all: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InboxResponse {
    pub messages: Vec<MessageSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MessageResponse {
    pub message: Message,
}

// --- Reply ---

#[derive(Debug, Serialize, Deserialize)]
pub struct ReplyRequest {
    pub message_id: String,
    pub body: String,
}

// --- Channels ---

#[derive(Debug, Serialize, Deserialize)]
pub struct ChannelRequest {
    pub channel: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChannelListResponse {
    pub channels: Vec<ChannelInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChannelInfo {
    pub name: String,
    pub server: String,
    pub joined: bool,
}

// --- Status ---

#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResponse {
    pub email_connected: bool,
    pub irc_connections: Vec<IrcConnectionStatus>,
    pub inbox_unread: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IrcConnectionStatus {
    pub server: String,
    pub connected: bool,
    pub nick: String,
    pub channels: Vec<String>,
}

// --- Generic ---

#[derive(Debug, Serialize, Deserialize)]
pub struct OkResponse {
    pub ok: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
}
