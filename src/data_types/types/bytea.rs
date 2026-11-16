use crate::data_types::{data_type::DataType, hex_helper::{bytes_to_hex_quad, parse_hex_quad_bytes}};

#[derive(Clone)]
pub struct Bytea;
impl DataType for Bytea {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let hex_strs = text.strip_prefix("\\x").unwrap_or(text);
        
        let hex_bytes = hex_strs.as_bytes();

        for chunk in hex_bytes.chunks(2) {
            if chunk.len() == 2 && let Some(hex_quad_byte) = parse_hex_quad_bytes(chunk) {
                bytes.push(hex_quad_byte);
            }
        }

        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        s.push_str("\\x");
        for &byte in raw_bytes {
            let [left, right] = bytes_to_hex_quad(byte);
            s.push(left);
            s.push(right);
        }
    }
    
    fn fixed_size(&self) -> usize {
        0
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
