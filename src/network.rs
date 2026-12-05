//! Minimal UDP networking (desktop only).

use std::net::{SocketAddr, ToSocketAddrs, UdpSocket as StdUdpSocket};

use crate::Result;

pub struct UdpSocket {
    inner: StdUdpSocket,
}

impl UdpSocket {
    pub fn bind(addr: impl ToSocketAddrs) -> Result<Self> {
        Ok(Self {
            inner: StdUdpSocket::bind(addr)?,
        })
    }

    pub fn connect(addr: impl ToSocketAddrs) -> Result<Self> {
        let socket = Self {
            inner: StdUdpSocket::bind("0.0.0.0:0")?,
        };
        socket.inner.connect(addr)?;
        Ok(socket)
    }

    pub fn local_addr(&self) -> Result<SocketAddr> {
        self.inner.local_addr().map_err(Into::into)
    }

    pub fn set_nonblocking(&self, nonblocking: bool) -> Result<()> {
        self.inner.set_nonblocking(nonblocking)?;
        Ok(())
    }

    pub fn send_to(&self, data: &[u8], addr: impl ToSocketAddrs) -> Result<usize> {
        Ok(self.inner.send_to(data, addr)?)
    }

    pub fn recv_from(&self, buffer: &mut [u8]) -> Result<(usize, SocketAddr)> {
        Ok(self.inner.recv_from(buffer)?)
    }

    pub fn send(&self, data: &[u8]) -> Result<usize> {
        Ok(self.inner.send(data)?)
    }

    pub fn recv(&self, buffer: &mut [u8]) -> Result<usize> {
        Ok(self.inner.recv(buffer)?)
    }
}

impl std::fmt::Debug for UdpSocket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UdpSocket")
            .field("addr", &self.inner.local_addr().ok())
            .finish()
    }
}

#[derive(Clone, Debug)]
pub enum WebSocketMessage {
    Text(String),
    Binary(Vec<u8>),
    Ping(Vec<u8>),
    Pong(Vec<u8>),
    Close,
}

pub struct WebSocket {
    inner: tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>,
}

impl WebSocket {
    pub fn connect(url: &str) -> Result<Self> {
        let (socket, _) = tungstenite::connect(url)?;
        Ok(Self { inner: socket })
    }

    pub fn send_text(&mut self, text: &str) -> Result<()> {
        self.inner.send(tungstenite::Message::Text(text.into()))?;
        Ok(())
    }

    pub fn send_binary(&mut self, data: &[u8]) -> Result<()> {
        self.inner
            .send(tungstenite::Message::Binary(data.to_vec().into()))?;
        Ok(())
    }

    pub fn read(&mut self) -> Result<Option<WebSocketMessage>> {
        match self.inner.read() {
            Ok(message) => Ok(Some(match message {
                tungstenite::Message::Text(text) => WebSocketMessage::Text(text.to_string()),
                tungstenite::Message::Binary(data) => WebSocketMessage::Binary(data.to_vec()),
                tungstenite::Message::Ping(data) => WebSocketMessage::Ping(data.to_vec()),
                tungstenite::Message::Pong(data) => WebSocketMessage::Pong(data.to_vec()),
                tungstenite::Message::Close(_) => WebSocketMessage::Close,
                tungstenite::Message::Frame(_) => return Ok(None),
            })),
            Err(tungstenite::Error::Io(err))
                if err.kind() == std::io::ErrorKind::WouldBlock =>
            {
                Ok(None)
            }
            Err(err) => Err(err.into()),
        }
    }

    pub fn set_nonblocking(&mut self, nonblocking: bool) -> Result<()> {
        match self.inner.get_mut() {
            tungstenite::stream::MaybeTlsStream::Plain(stream) => {
                stream.set_nonblocking(nonblocking)?;
            }
            _ => {}
        }
        Ok(())
    }
}

