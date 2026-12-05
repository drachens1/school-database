
#[derive(Clone)]
pub struct JsonbDataType;
impl JsonbDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {

        Ok(())
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {

    }
    
    pub fn fixed_size() -> usize {
        0
    }
    
    pub fn save_to(data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    pub fn load_from(input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
