use std::net::UdpSocket;

pub fn resolve(
    forwarder: &UdpSocket,
    resolver: &str,
    packet: &[u8],
) -> Result<Vec<u8>, String> {
    println!("Try resolving from {}", resolver);
    if forwarder.send_to(packet, resolver).is_err() {
        return Err(format!("Failed resolve from {}", resolver));
    };

    let mut buff = [0u8; 512];
    match forwarder.recv_from(&mut buff) {
        Ok((size, _)) => Ok(buff[..size].to_vec()),
        Err(e) => Err(format!("Receive error from forwarder: {}", e)),
    }
}

pub fn parse(packet: &[u8]) -> String {
    if packet.len() < 12 {
        return String::new()
    }

    let mut offset: usize = 12;
    let mut labels: Vec<String> = Vec::new();

    loop {
        let length: usize = packet[offset].into();
        if length == 0 {
            break;
        }
        offset +=  1;

        let label = &packet[offset..offset + length];
        match std::str::from_utf8(label) {
            Ok(s) => labels.push(s.to_string()),
            Err(_) => break,
        };
        offset += length;
    };

    labels.join(".")
}

pub fn blocked_response(packet: &[u8]) -> Vec<u8> {
    if packet.len() < 12 {
        return Vec::new()
    }
    let mut response: Vec<u8> = packet.to_vec();

    response[2] |= 0x80;
    response[6] = 0x00;
    response[7] = 0x01;

    let mut offset: usize = 12;
    loop {
        if offset >= packet.len() {
            return Vec::new();
        }

        let length: usize = packet[offset].into();
        offset += 1;
        if length == 0 {
            break;
        }
        offset += length;
    };
    offset += 4;

    response.truncate(offset);
    response.extend_from_slice(&[
        0xC0, 0x0C,
        0x00, 0x01,
        0x00, 0x01,
        0x00, 0x00, 0x00, 0x3C,
        0x00, 0x04,
        0x00, 0x00, 0x00, 0x00,
    ]);

    response
}
