use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PayloadType {
    Ping,
    Pong,
    Data,
}
