use school_database_common::command_response::CommandResponse;


pub struct ResponseWriter {
    current_data: Vec<u8>,
}
impl ResponseWriter {
    pub fn new() -> Self {
        Self {
            current_data: Default::default(),
        }
    }

    pub fn add_string(&mut self, string: String) {
        self.add_new_line_if_not_empty();
        self.current_data.extend(string.bytes().collect::<Vec<u8>>());
    }

    pub fn add_str(&mut self, str: &str) {
        self.add_new_line_if_not_empty();
        self.current_data.extend(str.bytes().collect::<Vec<u8>>());
    }

    pub fn add_str_no_nl(&mut self, str: &str) {
        self.current_data.extend(str.bytes().collect::<Vec<u8>>());
    }

    pub fn add_bytes(&mut self, bytes: &[u8]) {
        self.add_new_line_if_not_empty();
        self.current_data.extend_from_slice(bytes);
    }

    pub fn add_byte_vec(&mut self, byte_vec: Vec<u8>) {
        self.add_new_line_if_not_empty();
        self.current_data.extend(byte_vec);
    }

    pub fn add_new_line_if_not_empty(&mut self) {
        if !self.current_data.is_empty() {
            self.current_data.extend_from_slice(b"\n");
        }
    }

    pub fn add_command_response(&mut self, command_response: CommandResponse) {
        self.add_new_line_if_not_empty();
        self.add_string(match command_response {
            CommandResponse::Pong => "Pong".to_string(),
            CommandResponse::Authorised => "Authorised".to_string(),
            CommandResponse::UnAuthorised => "UnAuthorised".to_string(),
            CommandResponse::Failed(_) => todo!(),
        });
    }

    pub fn current_data(&self) -> &Vec<u8> {
        &self.current_data
    }
}
