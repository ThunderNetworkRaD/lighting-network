use super::*;

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.id.is_empty() {
            anyhow::bail!("node id cannot be empty");
        }

        if self.network.ping_interval_secs == 0 {
            anyhow::bail!("ping_interval_secs must be > 0");
        }

        if self.listeners.is_empty() {
            anyhow::bail!("at least one listener must be defined");
        }

        Ok(())
    }
}
