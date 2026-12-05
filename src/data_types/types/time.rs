
#[derive(Clone)]
pub struct TimeDataType;
impl TimeDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let mut parts = text.splitn(3, ":");
        if let (Some(hour_s), Some(minute_s), Some(second_s)) = (parts.next(), parts.next(), parts.next()) {
            if let Ok(hour) = hour_s.parse::<u8>() {
                bytes.push(hour);
            }
            if let Ok(minute) = minute_s.parse::<u8>() {
                bytes.push(minute);
            }
            if let Ok(second) = second_s.parse::<u8>() {
                bytes.push(second);
            }
        }
        Ok(())
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        let hour = raw_bytes[0];
        let minute = raw_bytes[1];
        let second = raw_bytes[2];
        s.push_str(&format!("{}:{}:{}", hour, minute, second));
    }
    
    pub fn fixed_size() -> usize {
        3
    }
    
    pub fn save_to(data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    pub fn load_from(input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
