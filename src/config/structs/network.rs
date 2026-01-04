use super::*;

#[derive(Debug, Deserialize)]
pub struct NetworkConfig {
    pub ping_interval_secs: u64,
    pub ping_timeout_secs: u64,
}
