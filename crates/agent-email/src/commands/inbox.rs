use agent_email_types::api::{InboxResponse, MessageResponse, OkResponse};
use agent_email_types::message::Source;

use crate::client::Client;

pub async fn list(
    client: &Client,
    source: Option<Source>,
    all: bool,
) -> anyhow::Result<InboxResponse> {
    let mut params = vec![];
    if let Some(src) = source {
        let s = match src {
            Source::Email => "email",
            Source::Irc => "irc",
        };
        params.push(format!("source={}", s));
    }
    if all {
        params.push("all=true".to_string());
    }

    let path = if params.is_empty() {
        "/v1/inbox".to_string()
    } else {
        format!("/v1/inbox?{}", params.join("&"))
    };

    let resp = client.get(&path).await?;
    Ok(serde_json::from_str(&resp)?)
}

pub async fn get(client: &Client, id: &str) -> anyhow::Result<MessageResponse> {
    let resp = client.get(&format!("/v1/inbox/{}", id)).await?;
    Ok(serde_json::from_str(&resp)?)
}

pub async fn mark_read(client: &Client, id: &str) -> anyhow::Result<OkResponse> {
    let resp = client.post(&format!("/v1/inbox/{}/read", id), "{}").await?;
    Ok(serde_json::from_str(&resp)?)
}

pub async fn archive(client: &Client, id: &str) -> anyhow::Result<OkResponse> {
    let resp = client
        .post(&format!("/v1/inbox/{}/archive", id), "{}")
        .await?;
    Ok(serde_json::from_str(&resp)?)
}
