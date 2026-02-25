use std::net::UdpSocket;
use std::time::Duration;
use std::collections::HashMap;

mod utils;
mod trie;

fn main() {
    let mut domain_trie = trie::Trie{node: HashMap::new()};
    domain_trie.add("example.com"); // block example.com
    domain_trie.add("*.example.net"); // block *.example.net (still can access example.net)

    let socket = match UdpSocket::bind("127.0.0.1:53") {
        Ok(val) => val,
        Err(e) => {
            eprintln!("Failed to start DNS server: {}", e);
            return;
        }
    };
    println!("DNS server listeing on 127.0.0.1:53");

    let forwarder_socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(sock) => {
            if sock.set_read_timeout(Some(Duration::from_secs(5))).is_err() {
                eprintln!("Failed to set timeout duration for forwarder socket.");
                return;
            }
            sock
        },
        Err(e) => {
            eprintln!("Failed to open forwarder socket: {}", e);
            return;
        }
    };

    let resolvers: Vec<&str> = vec![
        "1.1.1.1:53",
        "1.0.0.1:53",
        "9.9.9.9:53",
        "8.8.8.8:53",
        "8.8.4.4:53",
    ];
    let mut buffer = [0u8; 512];

    loop {
        let (size, src) = match socket.recv_from(&mut buffer) {
            Ok(val) => val,
            Err(e) => {
                eprintln!("Receive error: {}", e);
                continue;
            }
        };

        let domain = utils::parse(&buffer[..size]);
        println!("Requesting {} from {}", domain, src);

        if domain_trie.search(domain) {
            let blocked_response = utils::blocked_response(&buffer[..size]);
            if let Err(e) = socket.send_to(&blocked_response, src) {
                eprintln!("Failed to send response: {}", e);
            }
            continue;
        }

        let mut response = None;
        for resolver in &resolvers {
            match utils::resolve(&forwarder_socket, resolver, &buffer[..size]) {
                Ok(packet) => {
                    response = Some(packet);
                    break;
                },
                Err(e) => eprintln!("{}", e),
            }
        }

        if let Some(packet) = response {
            if let Err(e) = socket.send_to(&packet, src) {
                eprintln!("Failed to send response: {}", e);
            }
        } else {
            eprintln!("Failed to resolve.");
        }

    }
}
