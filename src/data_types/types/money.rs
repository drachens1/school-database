use crate::data_types::data_type::DataType;
use crate::data_types::types::int::IntDataType;

#[derive(Clone)]
pub struct MoneyDataType;
impl DataType for MoneyDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<i64>() {
            Ok(bigint) => { bytes.extend_from_slice(&bigint.to_le_bytes()); Ok(())},
            Err(e) => Err(format!("Failed to parse big int data type {}", e)),
        }
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        let bigint = i64::from_le_bytes(raw_bytes.try_into().unwrap());
        s.push_str(&format!("{}", bigint));
    }
    
    fn fixed_size(&self) -> usize {
        8
    }
}
