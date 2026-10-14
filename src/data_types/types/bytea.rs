use crate::data_types::data_type::DataType;

pub struct Bytea {
    bytes: Vec<u8>
}
impl<'command> DataType<'command> for Bytea {
    fn parse_from(text: &'command str) -> Result<Self, String> {
        let hex_strs = text.strip_prefix("\\x").unwrap_or(text);
        
        let hex_bytes = hex_strs.as_bytes();

        let mut bytes = Vec::with_capacity(hex_bytes.len() / 2);

        for chunk in hex_bytes.chunks(2) {
            if chunk.len() == 2 && let Some(hex_quad_byte) = parse_hex_quad_bytes(chunk) {
                bytes.push(hex_quad_byte);
            }
        }

        Ok(Bytea { bytes })
    }

    fn add_to(&self, s: &mut String) {
        s.push_str("\\x");
        for byte in self.bytes.clone() {
            let [left, right] = bytes_to_hex_quad(byte);
            s.push(left);
            s.push(right);
        }
    }
}

fn bytes_to_hex_quad(b: u8) -> [char; 2] {
    let right = b >> 4;
    let left = b & 0x0F;
    [byte_to_hex(right), byte_to_hex(left)]
}

fn byte_to_hex(b: u8) -> char {
    match b & 0x0F {
        0..=9 => (b'0' + (b & 0x0F)) as char,
        10..=15 => (b'a' + (b & 0x0F) - 10) as char,
        _ => '0',
    }
}

fn parse_hex_byte(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn parse_hex_quad_bytes(chunk: &[u8]) -> Option<u8> {
    if chunk.len() < 2 { return None; }
    let left = parse_hex_byte(chunk[0])?;
    let right = parse_hex_byte(chunk[1])?;
    Some((right << 4) | left)
}
