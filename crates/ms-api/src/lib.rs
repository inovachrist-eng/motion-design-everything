//! Local HTTP/WebSocket/SSE API bound to 127.0.0.1.

pub fn bind_address() -> String {
    format!("{}:{}", ms_core::DEFAULT_BIND_HOST, ms_core::DEFAULT_PORT)
}
