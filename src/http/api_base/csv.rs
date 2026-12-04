use laravel::http::Download;
use laravel::prelude::*;

/// Builds a CSV download in memory, AromaCare's `CsvExportService` for small and medium tables.
///
/// For very large tables, switch the export action to `Download::try_stream` with a model
/// `cursor()`, as the responses guide shows.
pub struct Csv {
    body: String,
}

impl Csv {
    pub fn new<I, S>(headers: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut csv = Self { body: String::new() };
        csv.push(headers);
        csv
    }

    pub fn push<I, S>(&mut self, cells: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let line: Vec<String> = cells.into_iter().map(|cell| escape(cell.as_ref())).collect();

        self.body.push_str(&line.join(","));
        self.body.push('\n');
    }

    /// The file is named `<name>-<UTC timestamp>.csv`, like AromaCare's exports.
    pub fn download(self, name: &str) -> Download {
        let stamp = laravel::now().format("%Y%m%d-%H%M%S");

        Download::new(format!("{name}-{stamp}.csv"), self.body)
    }

    pub fn as_str(&self) -> &str {
        &self.body
    }
}

fn escape(cell: &str) -> String {
    if cell.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_cells_that_need_it() {
        let mut csv = Csv::new(["id", "title"]);
        csv.push(["1", "Hello, \"world\""]);

        assert_eq!(csv.as_str(), "id,title\n1,\"Hello, \"\"world\"\"\"\n");
    }
}
