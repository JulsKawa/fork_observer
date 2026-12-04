use fork_observor::client::Client;

fn main() {
    let client = Client::default();

    let head = client.fetch_chain_head().unwrap();

    //println!("Chain head: {:?}", head);

    let peers = client.fetch_peers().unwrap();

    //println!("Peers: {:?}", peers);

    let height = head.height;

    peers.iter().for_each(|peer| {
        println!(
            "Peer: {:?}, Height: {}, Difference: {}",
            peer.connection.ip,
            peer.chain.length,
            (height as i64 - peer.chain.length as i64).abs()
        );
    });
}
