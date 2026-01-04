use super::*;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub id: String,
    pub network: NetworkConfig,
    pub database: DatabaseConfig,
    pub listeners: Vec<ListenerConfig>,
    pub peers: Vec<PeerConfig>,
}
