use csv::ReaderBuilder;
use std::io::{self, IsTerminal, Read};
use std::str::FromStr;

/// Represents a single pipe record from the CSV file.
#[derive(Debug, Clone, PartialEq)]
pub struct Pipe {
    pub pipe_no: String,
    pub length_ft: f64,
    pub start_node_no: String,
    pub end_node_no: String,
    pub internal_diameter_in: f64,
}

/// Error types for pipe loading operations.
#[derive(Debug, thiserror::Error)]
pub enum PipeError {
    #[error("CSV parsing error: {0}")]
    Csv(#[from] csv::Error),

    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("Missing required column: {0}")]
    MissingColumn(String),

    #[error("Invalid numeric value in column '{col}': '{value}'")]
    InvalidValue { col: String, value: String },
}

/// Load pipes from a CSV reader.
///
/// Expects columns: pipe_no, length_ft, start_node_no, end_node_no, internal_diameter_in
pub fn load_pipes_from_reader<R: Read>(reader: R) -> Result<Vec<Pipe>, PipeError> {
    let mut csv_reader = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(reader);

    let headers = csv_reader
        .headers()
        .map_err(|e| PipeError::Csv(e))?;

    // Validate required columns exist
    let required_cols = ["pipe_no", "length_ft", "start_node_no", "end_node_no", "internal_diameter_in"];
    for col in &required_cols {
        if !headers.iter().any(|h| h.trim() == *col) {
            return Err(PipeError::MissingColumn(col.to_string()));
        }
    }

    let pipe_no_idx = headers.iter().position(|h| h.trim() == "pipe_no").unwrap();
    let length_ft_idx = headers.iter().position(|h| h.trim() == "length_ft").unwrap();
    let start_node_no_idx = headers.iter().position(|h| h.trim() == "start_node_no").unwrap();
    let end_node_no_idx = headers.iter().position(|h| h.trim() == "end_node_no").unwrap();
    let internal_diameter_in_idx = headers.iter().position(|h| h.trim() == "internal_diameter_in").unwrap();

    let mut pipes = Vec::new();

    for result in csv_reader.records() {
        let record = result.map_err(PipeError::Csv)?;

        let pipe_no = record.get(pipe_no_idx).unwrap_or("").to_string();
        let length_ft_str = record.get(length_ft_idx).unwrap_or("");
        let start_node_no = record.get(start_node_no_idx).unwrap_or("").to_string();
        let end_node_no = record.get(end_node_no_idx).unwrap_or("").to_string();
        let internal_diameter_in_str = record.get(internal_diameter_in_idx).unwrap_or("");

        let length_ft = parse_f64(length_ft_str, "length_ft")?;
        let internal_diameter_in = parse_f64(internal_diameter_in_str, "internal_diameter_in")?;

        pipes.push(Pipe {
            pipe_no,
            length_ft,
            start_node_no,
            end_node_no,
            internal_diameter_in,
        });
    }

    Ok(pipes)
}

/// Calculate the total length of all pipes in feet.
pub fn total_length(pipes: &[Pipe]) -> f64 {
    pipes.iter().map(|p| p.length_ft).sum()
}

/// Load pipes from a file path.
pub fn load_pipes_from_file(path: &str) -> Result<Vec<Pipe>, PipeError> {
    let file = std::fs::File::open(path)?;
    load_pipes_from_reader(file)
}

/// Load pipes from stdin.
///
/// Returns an error if stdin is a terminal (no data piped in),
/// since that means the user likely forgot to provide a file or pipe data.
pub fn load_pipes_from_stdin() -> Result<Vec<Pipe>, PipeError> {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        return Err(PipeError::Io(io::Error::new(
            io::ErrorKind::Other,
            "No data piped to stdin. Either provide a CSV file with --file, or pipe CSV data into stdin (e.g., cat pipes.csv | pipe_length)",
        )));
    }
    let reader = stdin.lock();
    load_pipes_from_reader(reader)
}

/// Helper to parse a string into f64 with a nice error message.
fn parse_f64(value: &str, col: &str) -> Result<f64, PipeError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(PipeError::InvalidValue {
            col: col.to_string(),
            value: value.to_string(),
        });
    }
    f64::from_str(trimmed).map_err(|_| PipeError::InvalidValue {
        col: col.to_string(),
        value: value.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_csv() -> &'static str {
        "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
         P001,100.5,10,20,12.0\n\
         P002,200.0,20,30,10.0\n\
         P003,50.25,30,40,8.0\n"
    }

    #[test]
    fn test_load_pipes_from_reader() {
        let reader = sample_csv().as_bytes();
        let pipes = load_pipes_from_reader(reader).unwrap();

        assert_eq!(pipes.len(), 3);
        assert_eq!(pipes[0].pipe_no, "P001");
        assert_eq!(pipes[0].length_ft, 100.5);
        assert_eq!(pipes[0].start_node_no, "10");
        assert_eq!(pipes[0].end_node_no, "20");
        assert_eq!(pipes[0].internal_diameter_in, 12.0);

        assert_eq!(pipes[1].pipe_no, "P002");
        assert_eq!(pipes[1].length_ft, 200.0);

        assert_eq!(pipes[2].pipe_no, "P003");
        assert_eq!(pipes[2].length_ft, 50.25);
    }

    #[test]
    fn test_total_length() {
        let pipes = vec![
            Pipe {
                pipe_no: "P001".to_string(),
                length_ft: 100.0,
                start_node_no: "1".to_string(),
                end_node_no: "2".to_string(),
                internal_diameter_in: 10.0,
            },
            Pipe {
                pipe_no: "P002".to_string(),
                length_ft: 200.0,
                start_node_no: "2".to_string(),
                end_node_no: "3".to_string(),
                internal_diameter_in: 8.0,
            },
        ];

        assert!((total_length(&pipes) - 300.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_total_length_empty() {
        let pipes: Vec<Pipe> = vec![];
        assert!((total_length(&pipes) - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_total_length_single_pipe() {
        let pipes = vec![Pipe {
            pipe_no: "P001".to_string(),
            length_ft: 42.5,
            start_node_no: "1".to_string(),
            end_node_no: "2".to_string(),
            internal_diameter_in: 6.0,
        }];
        assert!((total_length(&pipes) - 42.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_load_pipes_missing_column() {
        let csv = "pipe_no,length_ft,start_node_no,end_node_no\nP001,100,10,20\n";
        let reader = csv.as_bytes();
        let result = load_pipes_from_reader(reader);
        assert!(result.is_err());
        match result.unwrap_err() {
            PipeError::MissingColumn(col) => assert_eq!(col, "internal_diameter_in"),
            _ => panic!("Expected MissingColumn error"),
        }
    }

    #[test]
    fn test_load_pipes_invalid_value() {
        let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
                   P001,not_a_number,10,20,12.0\n";
        let reader = csv.as_bytes();
        let result = load_pipes_from_reader(reader);
        assert!(result.is_err());
        match result.unwrap_err() {
            PipeError::InvalidValue { col, .. } => assert_eq!(col, "length_ft"),
            _ => panic!("Expected InvalidValue error"),
        }
    }

    #[test]
    fn test_load_pipes_empty_value() {
        let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
                   P001,,10,20,12.0\n";
        let reader = csv.as_bytes();
        let result = load_pipes_from_reader(reader);
        assert!(result.is_err());
        match result.unwrap_err() {
            PipeError::InvalidValue { col, .. } => assert_eq!(col, "length_ft"),
            _ => panic!("Expected InvalidValue error"),
        }
    }

    #[test]
    fn test_load_pipes_whitespace_in_values() {
        let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
                   P001, 100.5 , 10 , 20 , 12.0 \n";
        let reader = csv.as_bytes();
        let pipes = load_pipes_from_reader(reader).unwrap();
        assert_eq!(pipes[0].length_ft, 100.5);
    }

    #[test]
    fn test_load_pipes_many_rows() {
        let mut csv = String::from("pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n");
        for i in 0..1000 {
            csv.push_str(&format!("P{:04},10.0,{},{},{}\n", i, i, i + 1, 1.0));
        }
        let reader = csv.as_bytes();
        let pipes = load_pipes_from_reader(reader).unwrap();
        assert_eq!(pipes.len(), 1000);
        assert!((total_length(&pipes) - 10000.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_load_pipes_float_precision() {
        let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
                   P001,0.1,1,2,1.0\n\
                   P002,0.2,2,3,1.0\n\
                   P003,0.3,3,4,1.0\n";
        let reader = csv.as_bytes();
        let pipes = load_pipes_from_reader(reader).unwrap();
        let total = total_length(&pipes);
        // 0.1 + 0.2 + 0.3 = 0.6 (with floating point)
        assert!((total - 0.6).abs() < 1e-10);
    }

    #[test]
    fn test_load_pipes_negative_length() {
        let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
                   P001,-50.0,1,2,10.0\n";
        let reader = csv.as_bytes();
        let pipes = load_pipes_from_reader(reader).unwrap();
        assert_eq!(pipes[0].length_ft, -50.0);
        assert!((total_length(&pipes) - (-50.0)).abs() < f64::EPSILON);
    }

    #[test]
    fn test_load_pipes_zero_length() {
        let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
                   P001,0,1,2,10.0\n";
        let reader = csv.as_bytes();
        let pipes = load_pipes_from_reader(reader).unwrap();
        assert_eq!(pipes[0].length_ft, 0.0);
    }

    #[test]
    fn test_load_pipes_large_values() {
        let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
                   P001,999999999.99,1,2,120.0\n\
                   P002,1.0,2,3,0.5\n";
        let reader = csv.as_bytes();
        let pipes = load_pipes_from_reader(reader).unwrap();
        assert!((total_length(&pipes) - 1000000000.99).abs() < f64::EPSILON);
    }
}
