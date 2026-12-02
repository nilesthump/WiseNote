use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

pub(crate) struct TestEndpoint(TcpListener);

pub(crate) struct Call {
    socket: TcpStream,
    pub(crate) headers: String,
    pub(crate) body: Value,
}

impl TestEndpoint {
    pub(crate) async fn new() -> Self {
        Self(TcpListener::bind("127.0.0.1:0").await.unwrap())
    }

    pub(crate) fn url(&self, path: &str) -> String {
        let addr = self.0.local_addr().unwrap();
        format!("http://{addr}{path}")
    }

    pub(crate) async fn receive(&self) -> Call {
        let (stream, _) = self.0.accept().await.unwrap();
        let mut socket = BufReader::new(stream);
        let mut headers = String::new();
        let mut size = 0;
        loop {
            let mut line = String::new();
            assert_ne!(socket.read_line(&mut line).await.unwrap(), 0);
            if line == "\r\n" {
                break;
            }
            if let Some(len) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                size = len.trim().parse().unwrap();
            }
            headers.push_str(&line);
        }
        let mut bytes = vec![0; size];
        socket.read_exact(&mut bytes).await.unwrap();
        Call {
            socket: socket.into_inner(),
            headers,
            body: if size == 0 {
                Value::Null
            } else {
                serde_json::from_slice(&bytes).unwrap()
            },
        }
    }
}

impl Call {
    #[cfg(windows)]
    pub(crate) fn has_bearer(&self, expected: &str) -> bool {
        self.headers
            .lines()
            .filter_map(|line| line.split_once(':'))
            .any(|(name, value)| {
                name.eq_ignore_ascii_case("authorization")
                    && value.trim().strip_prefix("Bearer ") == Some(expected)
            })
    }

    pub(crate) async fn respond(mut self, status: u16, body: &Value) {
        let body = body.to_string();
        let reply = format!(
            "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        self.socket.write_all(reply.as_bytes()).await.unwrap();
    }
}
