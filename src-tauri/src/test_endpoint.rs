use serde_json::{Value, json};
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
    pub(crate) async fn stream(mut self) -> EventStream {
        assert_eq!(self.body["stream"], true);
        self.socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n").await.unwrap();
        EventStream(self.socket)
    }

    pub(crate) async fn report(self, html: &str) {
        let mut stream = self.stream().await;
        stream.content(html).await;
        stream.finish().await;
    }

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

pub(crate) struct EventStream(TcpStream);

impl EventStream {
    pub(crate) async fn chunk(&mut self, bytes: &[u8]) {
        let header = format!("{:x}\r\n", bytes.len());
        self.0.write_all(header.as_bytes()).await.unwrap();
        self.0.write_all(bytes).await.unwrap();
        self.0.write_all(b"\r\n").await.unwrap();
    }

    pub(crate) async fn content(&mut self, html: &str) {
        let event = json!({"choices":[{"index":0,"delta":{"content":html},"finish_reason":null}]});
        self.chunk(format!("data: {event}\n\n").as_bytes()).await;
    }

    pub(crate) async fn finish(mut self) {
        self.chunk(b"data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n").await;
        self.0.write_all(b"0\r\n\r\n").await.unwrap();
    }
}
