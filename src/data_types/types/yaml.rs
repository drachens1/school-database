
#[derive(Clone)]
pub struct YamlDataType;
impl YamlDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        bytes.extend_from_slice(text.as_bytes());
        Ok(())    
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        if let Ok(yaml_str) = std::str::from_utf8(raw_bytes) {
            s.push_str(yaml_str);
        }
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
