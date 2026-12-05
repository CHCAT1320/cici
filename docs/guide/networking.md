# 网络

桌面端提供 UDP 与 WebSocket；WASM 目标请使用浏览器 WebSocket/WebRTC。

## UDP

```rust
let socket = network::UdpSocket::bind("0.0.0.0:4000")?;
socket.set_nonblocking(true)?;

let mut buf = [0u8; 1024];
if let Ok((len, addr)) = socket.recv_from(&mut buf) {
    socket.send_to(&buf[..len], addr)?;
}
```

## WebSocket

```rust
let mut ws = network::WebSocket::connect("ws://127.0.0.1:8080")?;
ws.send_text("hello")?;

if let Some(message) = ws.read()? {
    match message {
        network::WebSocketMessage::Text(text) => println!("{text}"),
        network::WebSocketMessage::Binary(data) => println!("{} bytes", data.len()),
        network::WebSocketMessage::Ping(_) => {}
        network::WebSocketMessage::Pong(_) => {}
        network::WebSocketMessage::Close => {}
    }
}
```

`read()` 在非阻塞模式下没有数据时返回 `Ok(None)`。
