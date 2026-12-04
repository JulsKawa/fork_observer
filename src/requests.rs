use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Envelope<T> {
    pub code: i32,
    pub data: T,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChainHead {
    pub difficulty: f64,
    pub hash: String,
    pub height: u64,
    #[serde(rename = "is_janushash")]
    pub is_janushash: bool,
    pub pin_hash: String,
    pub pin_height: u64,
    pub synced: bool,
    pub worksum: f64,
    pub worksum_hex: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Peer {
    pub chain: ChainPart,
    pub connection: ConnectionPart,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ChainPart {
    pub length: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ConnectionPart {
    pub ip: String,
}
