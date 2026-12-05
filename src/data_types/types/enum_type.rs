
#[derive(Clone)]
pub struct EnumDataType;
impl EnumDataType {
    pub fn parse_from(options: &Vec<String>, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let index = options
            .iter()
            .position(|opt| opt == text)
            .ok_or_else(|| format!("Invalid enum option: '{}'", text))?;
        
        if options.len() <= 255 {
            bytes.push(index as u8);
        } else {
            bytes.extend_from_slice(&(index as u16).to_le_bytes());
        }
        Ok(())
    }

    pub fn add_to(options: &Vec<String>, raw_bytes: &[u8], s: &mut String) {
        if options.len() <= 255 {
            s.push_str(options.get(raw_bytes[0] as usize).unwrap());
        } else {
            s.push_str(options.get(u16::from_le_bytes(raw_bytes.try_into().unwrap()) as usize).unwrap());
        }
    }
    
    pub fn fixed_size(options: &Vec<String>) -> usize {
        if options.len() <= 255 {
            1
        } else {
            2
        }
    }
    
    pub fn save_to(options: &Vec<String>, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    pub fn load_from(options: &Vec<String>, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct EnumRepresentation {
    pub options: Vec<String>,
}

