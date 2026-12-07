
#[derive(Clone)]
pub struct SmallIntDataType;
impl SmallIntDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<i16>() {
            Ok(smallint) => { bytes.extend_from_slice(&smallint.to_le_bytes()); Ok(())},
            Err(e) => Err(format!("Failed to parse small int data type {}", e)),
        }
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        let smallint = i16::from_le_bytes(raw_bytes.try_into().unwrap());
        s.push_str(&format!("{}", smallint));
    }
    
    pub fn fixed_size() -> usize {
        2
    }
    
    pub fn save_to(data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    pub fn load_from(input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}


