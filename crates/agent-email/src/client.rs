use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::Request;
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;

pub struct Client {
    socket_path: String,
}

impl Client {
    pub fn new(socket_path: String) -> Self {
        Self { socket_path }
    }

    async fn connect(&self) -> anyhow::Result<hyper::client::conn::http1::SendRequest<Full<Bytes>>> {
        let stream = UnixStream::connect(&self.socket_path).await.map_err(|e| {
            anyhow::anyhow!(
                "Failed to connect to daemon at '{}': {}. Is agent-emaild running?",
                self.socket_path,
                e
            )
        })?;

        let io = TokioIo::new(stream);
        let (sender, conn) = hyper::client::conn::http1::handshake(io).await?;

        tokio::spawn(async move {
            if let Err(e) = conn.await {
                eprintln!("Connection error: {}", e);
            }
        });

        Ok(sender)
    }

    pub async fn get(&self, path: &str) -> anyhow::Result<String> {
        let mut sender = self.connect().await?;

        let req = Request::builder()
            .method("GET")
            .uri(path)
            .header("Host", "localhost")
            .body(Full::new(Bytes::new()))?;

        let resp = sender.send_request(req).await?;
        let status = resp.status();
        let body = resp.into_body().collect().await?.to_bytes();
        let body_str = String::from_utf8(body.to_vec())?;

        if !status.is_success() {
            anyhow::bail!("Server returned {}: {}", status, body_str);
        }

        Ok(body_str)
    }

    /// Open an SSE stream and return a reader that yields lines.
    pub async fn sse(&self, path: &str) -> anyhow::Result<BufReader<tokio::io::DuplexStream>> {
        let stream = UnixStream::connect(&self.socket_path).await.map_err(|e| {
            anyhow::anyhow!(
                "Failed to connect to daemon at '{}': {}. Is agent-emaild running?",
                self.socket_path,
                e
            )
        })?;

        // Write raw HTTP request - we need to stream the response body
        let req = format!(
            "GET {} HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\n\r\n",
            path
        );

        let (local_read, mut local_write) = tokio::io::duplex(8192);

        let (read_half, mut write_half) = stream.into_split();

        // Send request
        use tokio::io::AsyncWriteExt;
        write_half.write_all(req.as_bytes()).await?;

        // Spawn a task to forward response data to the duplex stream,
        // skipping HTTP headers
        tokio::spawn(async move {
            let mut reader = BufReader::new(read_half);
            let mut line = String::new();

            // Skip HTTP response headers (read until empty line)
            loop {
                line.clear();
                match reader.read_line(&mut line).await {
                    Ok(0) => return,
                    Ok(_) => {
                        if line.trim().is_empty() {
                            break;
                        }
                    }
                    Err(_) => return,
                }
            }

            // Forward the rest (SSE body) to the duplex stream
            match tokio::io::copy(&mut reader, &mut local_write).await {
                Ok(_) => {}
                Err(_) => {}
            }
        });

        Ok(BufReader::new(local_read))
    }

    pub async fn post(&self, path: &str, json_body: &str) -> anyhow::Result<String> {
        let mut sender = self.connect().await?;

        let req = Request::builder()
            .method("POST")
            .uri(path)
            .header("Host", "localhost")
            .header("Content-Type", "application/json")
            .body(Full::new(Bytes::from(json_body.to_owned())))?;

        let resp = sender.send_request(req).await?;
        let status = resp.status();
        let body = resp.into_body().collect().await?.to_bytes();
        let body_str = String::from_utf8(body.to_vec())?;

        if !status.is_success() {
            anyhow::bail!("Server returned {}: {}", status, body_str);
        }

        Ok(body_str)
    }
}
