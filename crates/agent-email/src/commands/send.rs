use agent_email_types::api::{ReplyRequest, SendRequest, SendResponse};
use agent_email_types::message::Source;

use crate::client::Client;

pub async fn send(
    client: &Client,
    channel: Source,
    to: String,
    subject: Option<String>,
    body: String,
) -> anyhow::Result<SendResponse> {
    let req = SendRequest {
        channel,
        to,
        subject,
        body,
    };
    let json = serde_json::to_string(&req)?;
    let resp = client.post("/v1/send", &json).await?;
    Ok(serde_json::from_str(&resp)?)
}

pub async fn reply(client: &Client, message_id: String, body: String) -> anyhow::Result<SendResponse> {
    let req = ReplyRequest { message_id, body };
    let json = serde_json::to_string(&req)?;
    let resp = client.post("/v1/reply", &json).await?;
    Ok(serde_json::from_str(&resp)?)
}
