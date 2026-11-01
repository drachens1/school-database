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

    pub fn write_to_response_writer(mut self, response_writer: &mut ResponseWriter) {
        if self.columns.is_empty() {
            return response_writer.add_str("Table was empty");
        }

        let headers: Vec<&str> = self.columns.keys().copied().collect();
        let num_rows = self.columns.values().map(|v| v.len()).max().unwrap_or(0);

        let col_widths: Vec<usize> = headers
            .iter()
            .map(|h| h.len())
            .collect();

        Self::separator(&col_widths, response_writer);

        response_writer.add_str("|");
        for (i, header) in headers.iter().enumerate() {
            response_writer.add_str(&format!(" {:<width$} |", header, width = col_widths[i]));
        }
        response_writer.add_str("\n");

        Self::separator(&col_widths, response_writer);

        for id in 0..num_rows {
            response_writer.add_str("|");
            for (col_idx, header) in headers.iter().enumerate() {
                if let Some(row_data) = self.columns.get(header).unwrap().get(id) {
                    response_writer.add_str(&format!(" {:<width$} |", row_data, width = col_widths[col_idx]));
                }
            }
            response_writer.add_str("\n");
        }

        Self::separator(&col_widths, response_writer);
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

