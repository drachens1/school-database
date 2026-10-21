pub fn bytes_to_hex_quad(b: u8) -> [char; 2] {
    let right = b >> 4;
    let left = b & 0x0F;
    [byte_to_hex(right), byte_to_hex(left)]
}

pub fn byte_to_hex(b: u8) -> char {
    match b & 0x0F {
        0..=9 => (b'0' + (b & 0x0F)) as char,
        10..=15 => (b'a' + (b & 0x0F) - 10) as char,
        _ => '0',
    }
}

pub fn parse_hex_byte(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn parse_hex_quad_bytes(chunk: &[u8]) -> Option<u8> {
    if chunk.len() < 2 { return None; }
    let left = parse_hex_byte(chunk[0])?;
    let right = parse_hex_byte(chunk[1])?;
    Some((right << 4) | left)
}
