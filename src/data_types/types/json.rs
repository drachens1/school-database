use crate::data_types::data_type::DataType;


pub struct JsonDataType<'command> {
    json_text: &'command str
}

impl<'command> DataType<'command> for JsonDataType<'command> {
    fn parse_from(text: &'command str) -> Result<Self, String> {
        Ok(JsonDataType { json_text: text })
    }

    fn add_to(&self, s: &mut String) {
        s.push_str(self.json_text);
    }
}
