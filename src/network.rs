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
