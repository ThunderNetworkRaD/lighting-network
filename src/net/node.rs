use super::*;

/// Identifier of a node in the overlay.
///
/// Kept as a thin wrapper to make the type explicit in APIs.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub String);
