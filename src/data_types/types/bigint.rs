use crate::data_types::save::save_manager::SaveManager;


#[derive(Clone)]
pub struct BigIntDataType;
impl BigIntDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<i64>() {
            Ok(bigint) => { bytes.extend_from_slice(&bigint.to_le_bytes()); Ok(())},
            Err(e) => Err(format!("Failed to parse big int data type {}", e)),
        }
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        let bigint = i64::from_le_bytes(raw_bytes.try_into().unwrap());
        s.push_str(&format!("{}", bigint));
    }
    
    pub fn fixed_size() -> usize {
        8
    }
    
    pub fn save_to(data: &[u8], save_man: &mut SaveManager) -> Result<(), String> {
        save_man.extend(data);
        Ok(())
    }
    
    pub fn load_from(input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}


