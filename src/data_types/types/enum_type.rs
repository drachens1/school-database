use crate::data_types::data_type::DataType;

pub struct EnumDataType {
    enum_representation: EnumRepresentation,
}
impl DataType for EnumDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let index: usize = 0;

        if self.enum_representation.options.len() <= 255 {
            bytes.push(index as u8);
        } else {
            bytes.extend_from_slice(&(index as u16).to_le_bytes());
        }
        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        if self.enum_representation.options.len() <= 255 {
            s.push_str(self.enum_representation.options.get(raw_bytes[0] as usize).unwrap());
        } else {
            s.push_str(self.enum_representation.options.get(u16::from_le_bytes(raw_bytes.try_into().unwrap()) as usize).unwrap());
        }
    }
}

pub struct EnumRepresentation {
    options: Vec<String>
}

