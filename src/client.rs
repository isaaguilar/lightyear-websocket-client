use crate::WebSocketError;
use aeronet_io::connection::PeerAddr;
use aeronet_websocket::client::{ClientConfig, WebSocketClient};
use alloc::format;
use bevy_app::{App, Plugin};
use bevy_ecs::{
    error::Result,
    prelude::{Commands, Component, Entity, EntityCommand, Name, Query, Trigger, Without, World},
};
use lightyear_aeronet::{AeronetLinkOf, AeronetPlugin};
use lightyear_link::{Link, LinkStart, Linked, Linking};

pub struct WebSocketClientPlugin;

impl Plugin for WebSocketClientPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<AeronetPlugin>() {
            app.add_plugins(AeronetPlugin);
        }
        app.add_plugins(aeronet_websocket::client::WebSocketClientPlugin);
        app.add_observer(Self::link);
    }
}

/// WebSocket session implementation which acts as a dedicated client,
/// connecting to a target endpoint.
///
/// The [`PeerAddr`] component will be used to find the server_addr.
///
/// Use [`WebSocketClient::connect`] to start a connection.
#[derive(Component)]
#[require(Link)]
pub struct WebSocketClientIo {
    pub config: ClientConfig,
}

#[derive(Component)]
pub struct WebSocketUrl(pub String);

impl WebSocketUrl {
    pub fn from(s: impl Into<String>) -> Self {
        Self(s.into())
    }
}

impl WebSocketClientPlugin {
    fn link(
        trigger: Trigger<LinkStart>,
        query: Query<
            (
                Entity,
                &WebSocketClientIo,
                Option<&WebSocketUrl>,
                Option<&PeerAddr>,
            ),
            (Without<Linking>, Without<Linked>),
        >,
        mut commands: Commands,
    ) -> Result {
        if let Ok((entity, client, url, peer_addr)) = query.get(trigger.target()) {
            let config = client.config.clone();
            let target = if let Some(addr) = url {
                addr.0.clone()
            } else if let Some(addr) = peer_addr {
                format!("wss://{}", addr.0)
            } else {
                return Err(WebSocketError::PeerAddrMissing.into());
            };
            commands.queue(move |world: &mut World| -> Result {
                let entity_mut =
                    world.spawn((AeronetLinkOf(entity), Name::from("WebSocketClient")));
                WebSocketClient::connect(config, target).apply(entity_mut);
                Ok(())
            });
        }
        Ok(())
    }
}
