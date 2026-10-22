use crate::{command::response_writers::response_writer::ResponseWriter, helper::FxIndexMap};

pub struct TableResponseWriter<'response> {
    columns: FxIndexMap<&'response str, Vec<&'response str>>
}

impl<'response> TableResponseWriter<'response> {
    pub fn new() -> Self {
        Self {
            columns: FxIndexMap::default()
        }
    }

    pub fn add_data(&mut self, column: &'response str, data: &'response str) {
        self.columns.entry(column).or_default().push(data);
    }


    fn separator(widths: &[usize], response_writer: &mut ResponseWriter) {
        response_writer.add_str("+");

        for w in widths {
            response_writer.add_str(&"-".repeat(w + 2));
            response_writer.add_str("+");
        }

        response_writer.add_str("\n");
    }
}

