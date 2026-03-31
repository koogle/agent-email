use agent_email_types::api::StatusResponse;

use crate::client::Client;

pub async fn status(client: &Client) -> anyhow::Result<StatusResponse> {
    let resp = client.get("/v1/status").await?;
    Ok(serde_json::from_str(&resp)?)
}
