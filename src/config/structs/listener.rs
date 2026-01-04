use super::*;

#[derive(Debug, Deserialize)]
pub struct ListenerConfig {
    pub ip: IpAddr,
    pub port: u16,
    pub protocols: Vec<Protocol>,
}
