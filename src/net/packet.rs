use super::*;

pub const PACKET_VERSION: u8 = 1;

/// Network packet for the overlay protocol.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Packet {
    pub version: u16,
    pub source: NodeId,
    pub destination: NodeId,
    pub path: Vec<NodeId>,
    pub payload_type: PayloadType,
    pub payload: Bytes,
    pub hash: [u8; 32],
}

impl Packet {
    /// Compute the BLAKE3 hash of the current payload.
    pub fn compute_hash(&self) -> [u8; 32] {
        // blake3::hash returns a 32-byte digest (Hash) by default.
        *blake3::hash(&self.payload).as_bytes()
    }

    /// Verify that `self.hash` matches the current payload.
    pub fn verify_hash(&self) -> bool {
        self.hash == self.compute_hash()
    }

    /// Convenience constructor that fills `hash` from `payload`.
    pub fn new(
        version: u16,
        source: NodeId,
        destination: NodeId,
        path: Vec<NodeId>,
        payload_type: PayloadType,
        payload: Bytes,
    ) -> Self {
        let mut pkt = Self {
            version,
            source,
            destination,
            path,
            payload_type,
            payload,
            hash: [0u8; 32],
        };
        pkt.hash = pkt.compute_hash();
        pkt
    }
}
