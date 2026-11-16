use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct EnumDataType {
    pub options: Vec<String>,
}
impl DataType for EnumDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let index = self.options
            .iter()
            .position(|opt| opt == text)
            .ok_or_else(|| format!("Invalid enum option: '{}'", text))?;
        
        if self.options.len() <= 255 {
            bytes.push(index as u8);
        } else {
            bytes.extend_from_slice(&(index as u16).to_le_bytes());
        }
        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        if self.options.len() <= 255 {
            s.push_str(self.options.get(raw_bytes[0] as usize).unwrap());
        } else {
            s.push_str(self.options.get(u16::from_le_bytes(raw_bytes.try_into().unwrap()) as usize).unwrap());
        }
    }
    
    fn fixed_size(&self) -> usize {
        if self.options.len() <= 255 {
            1
        } else {
            2
        }
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct EnumRepresentation {
    pub options: Vec<String>,
}

