use crate::requests::*;

pub struct Client {
    // Only an url because we won't reuse the client for many requests.
    url: String,
}

impl Default for Client {
    fn default() -> Self {
        Client {
            url: String::from("http://127.0.0.1:3000"),
        }
    }
}

impl Client {
    pub fn new(url: String) -> Self {
        Client { url }
    }
    pub fn fetch_chain_head(&self) -> Result<ChainHead, Box<dyn std::error::Error>> {
        let url = format!("{}/chain/head", self.url);
        let body = reqwest::blocking::get(&url)?.error_for_status()?.text()?;
        let envelope: Envelope<ChainHead> = serde_json::from_str(&body)?;
        Ok(envelope.data)
    }
    pub fn fetch_peers(&self) -> Result<Vec<Peer>, Box<dyn std::error::Error>> {
        let url = format!("{}/peers/connected", self.url);
        let body = reqwest::blocking::get(&url)?.error_for_status()?.text()?;
        //println!("Response body: {}", body);
        let peers: Vec<Peer> = serde_json::from_str(&body)?;
        Ok(peers)
    }
}
