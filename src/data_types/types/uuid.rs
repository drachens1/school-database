use crate::data_types::hex_helper::{bytes_to_hex_quad, parse_hex_quad_bytes};

#[derive(Clone)]
pub struct UuidDataType;
impl UuidDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let uuid_str = text.replace("-", "");

        let uuid_bytes = uuid_str.as_bytes();

        for chunk in uuid_bytes.chunks(2) {
            if chunk.len() == 2 && let Some(hex_quad_byte) = parse_hex_quad_bytes(chunk) {
                bytes.push(hex_quad_byte);
            }
        }

        Ok(())
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        for (i, &byte) in raw_bytes.iter().enumerate() {
            let [left, right] = bytes_to_hex_quad(byte);
            if i == 3 || i == 5 || i == 7 || i == 9 {
                s.push('-');
            }
            s.push(left);
            s.push(right);
        }
    }
    
    pub fn fixed_size() -> usize {
        16
    }
    
    pub fn save_to(data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    pub fn load_from(input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
