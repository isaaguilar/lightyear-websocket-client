#![cfg_attr(docsrs, feature(doc_cfg, doc_auto_cfg))]
extern crate aeronet_io;
extern crate aeronet_websocket;
extern crate alloc;
extern crate bevy_app;
extern crate bevy_ecs;
extern crate lightyear;
extern crate lightyear_aeronet;
extern crate lightyear_link;

use alloc::string::String;

pub mod client;

#[derive(thiserror::Error, Debug)]
pub enum WebSocketError {
    #[error("the certificate hash `{0}` is invalid")]
    Certificate(String),
    #[error("PeerAddr is required to start the WebSocketClientIo link")]
    PeerAddrMissing,
    #[error("LocalAddr is required to start the WebSocketServerIo")]
    LocalAddrMissing,
}

pub mod prelude {
    pub use crate::WebSocketError;
    pub use aeronet_websocket::*;

    pub mod client {
        pub use crate::client::WebSocketClientIo;
        pub use crate::client::WebSocketUrl;
        pub use aeronet_websocket::client::ClientConfig;
    }
}
