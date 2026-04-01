use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub email: Option<EmailConfig>,
    #[serde(default)]
    pub irc: Vec<IrcConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Path to the Unix domain socket.
    /// Defaults to $XDG_RUNTIME_DIR/agent-email/agent-emaild.sock
    pub socket_path: Option<String>,
    /// Path to the SQLite database file.
    /// Defaults to $XDG_DATA_HOME/agent-email/messages.db
    pub db_path: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            socket_path: None,
            db_path: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailConfig {
    pub imap_host: String,
    #[serde(default = "default_imap_port")]
    pub imap_port: u16,
    pub smtp_host: String,
    #[serde(default = "default_smtp_port")]
    pub smtp_port: u16,
    pub username: String,
    /// Shell command to retrieve the password
    pub password_command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IrcConfig {
    pub server: String,
    #[serde(default = "default_irc_port")]
    pub port: u16,
    #[serde(default = "default_true")]
    pub tls: bool,
    pub nick: String,
    #[serde(default)]
    pub channels: Vec<String>,
    pub password_command: Option<String>,
}

fn default_imap_port() -> u16 {
    993
}

fn default_smtp_port() -> u16 {
    587
}

fn default_irc_port() -> u16 {
    6697
}

fn default_true() -> bool {
    true
}

impl Config {
    pub fn socket_path(&self) -> String {
        if let Some(ref path) = self.server.socket_path {
            return path.clone();
        }
        if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
            return format!("{}/agent-email/agent-emaild.sock", runtime_dir);
        }
        "/tmp/agent-email/agent-emaild.sock".to_string()
    }

    pub fn db_path(&self) -> String {
        if let Some(ref path) = self.server.db_path {
            return path.clone();
        }
        if let Ok(data_dir) = std::env::var("XDG_DATA_HOME") {
            return format!("{}/agent-email/messages.db", data_dir);
        }
        if let Ok(home) = std::env::var("HOME") {
            return format!("{}/.local/share/agent-email/messages.db", home);
        }
        "/tmp/agent-email/messages.db".to_string()
    }
}
