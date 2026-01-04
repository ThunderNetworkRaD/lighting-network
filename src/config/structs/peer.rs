use super::*;

/// Configuration structure for a network peer.
/// Includes fields for the peer's ID, IP address, port, and communication protocol.
#[derive(Debug, Deserialize)]
pub struct PeerConfig {
    pub id: String,
    pub ip: IpAddr,
    pub port: u16,
    pub protocol: Protocol,
}
