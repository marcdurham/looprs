use pipe_length::{elevation_change, find_output_nodes, find_source, load_nodes_from_file, load_nodes_from_reader, load_pipes_from_file, load_pipes_from_reader, total_length, Node, Pipe};


/// Integration tests using fixture CSV files from tests/fixtures/
mod fixtures {
    pub fn path(name: &str) -> String {
        format!("tests/fixtures/{}", name)
    }
}

// ── load_pipes_from_file integration tests ──────────────────────────

#[test]
fn test_load_basic_csv() {
    let pipes = load_pipes_from_file(&fixtures::path("basic.csv")).unwrap();
    assert_eq!(pipes.len(), 3);
    assert_eq!(pipes[0].pipe_no, "P001");
    assert_eq!(pipes[0].length_ft, 100.5);
    assert_eq!(pipes[1].pipe_no, "P002");
    assert_eq!(pipes[1].length_ft, 200.0);
    assert_eq!(pipes[2].pipe_no, "P003");
    assert_eq!(pipes[2].length_ft, 50.25);
}

#[test]
fn test_load_five_pipes_csv() {
    let pipes = load_pipes_from_file(&fixtures::path("five_pipes.csv")).unwrap();
    assert_eq!(pipes.len(), 5);
    assert!((total_length(&pipes) - 1500.0).abs() < f64::EPSILON);
}

#[test]
fn test_load_three_pipes_csv() {
    let pipes = load_pipes_from_file(&fixtures::path("three_pipes.csv")).unwrap();
    assert_eq!(pipes.len(), 3);
    assert!((total_length(&pipes) - 600.0).abs() < f64::EPSILON);
}

#[test]
fn test_load_zero_length_csv() {
    let pipes = load_pipes_from_file(&fixtures::path("zero_length.csv")).unwrap();
    assert_eq!(pipes.len(), 1);
    assert_eq!(pipes[0].length_ft, 0.0);
    assert!((total_length(&pipes) - 0.0).abs() < f64::EPSILON);
}

#[test]
fn test_load_negative_length_csv() {
    let pipes = load_pipes_from_file(&fixtures::path("negative_length.csv")).unwrap();
    assert_eq!(pipes.len(), 2);
    assert!((total_length(&pipes) - 50.0).abs() < f64::EPSILON);
}

#[test]
fn test_load_float_precision_csv() {
    let pipes = load_pipes_from_file(&fixtures::path("float_precision.csv")).unwrap();
    assert_eq!(pipes.len(), 3);
    let total = total_length(&pipes);
    assert!((total - 0.6).abs() < 1e-10);
}

#[test]
fn test_load_missing_column_csv() {
    let result = load_pipes_from_file(&fixtures::path("missing_column.csv"));
    assert!(result.is_err());
}

#[test]
fn test_load_invalid_number_csv() {
    let result = load_pipes_from_file(&fixtures::path("invalid_number.csv"));
    assert!(result.is_err());
}

#[test]
fn test_load_nonexistent_file() {
    let result = load_pipes_from_file("tests/fixtures/nonexistent.csv");
    assert!(result.is_err());
}

// ── load_pipes_from_reader integration tests ────────────────────────

#[test]
fn test_load_from_reader_basic() {
    let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
               P001,100.0,1,2,10.0\n\
               P002,200.0,2,3,8.0\n";
    let pipes = load_pipes_from_reader(csv.as_bytes()).unwrap();
    assert_eq!(pipes.len(), 2);
    assert!((total_length(&pipes) - 300.0).abs() < f64::EPSILON);
}

#[test]
fn test_load_from_reader_empty_csv() {
    let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n";
    let pipes = load_pipes_from_reader(csv.as_bytes()).unwrap();
    assert_eq!(pipes.len(), 0);
    assert!((total_length(&pipes) - 0.0).abs() < f64::EPSILON);
}

#[test]
fn test_load_from_reader_single_pipe() {
    let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
               P001,42.5,1,2,6.0\n";
    let pipes = load_pipes_from_reader(csv.as_bytes()).unwrap();
    assert_eq!(pipes.len(), 1);
    assert!((total_length(&pipes) - 42.5).abs() < f64::EPSILON);
}

#[test]
fn test_load_from_reader_missing_column() {
    let csv = "pipe_no,length_ft,start_node_no,end_node_no\nP001,100,1,2\n";
    let result = load_pipes_from_reader(csv.as_bytes());
    assert!(result.is_err());
}

#[test]
fn test_load_from_reader_invalid_number() {
    let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
               P001,abc,1,2,10.0\n";
    let result = load_pipes_from_reader(csv.as_bytes());
    assert!(result.is_err());
}

#[test]
fn test_load_from_reader_empty_length_field() {
    let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
               P001,,1,2,10.0\n";
    let result = load_pipes_from_reader(csv.as_bytes());
    assert!(result.is_err());
}

// ── total_length integration tests ──────────────────────────────────

#[test]
fn test_total_length_basic() {
    let pipes = vec![
        Pipe {
            pipe_no: "P001".into(),
            length_ft: 100.0,
            start_node_no: "1".into(),
            end_node_no: "2".into(),
            internal_diameter_in: 10.0,
        },
        Pipe {
            pipe_no: "P002".into(),
            length_ft: 200.0,
            start_node_no: "2".into(),
            end_node_no: "3".into(),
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
fn test_total_length_large_values() {
    let pipes = vec![
        Pipe {
            pipe_no: "P001".into(),
            length_ft: 999999999.99,
            start_node_no: "1".into(),
            end_node_no: "2".into(),
            internal_diameter_in: 120.0,
        },
        Pipe {
            pipe_no: "P002".into(),
            length_ft: 1.0,
            start_node_no: "2".into(),
            end_node_no: "3".into(),
            internal_diameter_in: 0.5,
        },
    ];
    assert!((total_length(&pipes) - 1000000000.99).abs() < f64::EPSILON);
}

// ── CLI binary integration tests ────────────────────────────────────

/// Helper to run the compiled binary and capture stdout.
fn run_pipe_length(args: &[&str]) -> String {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_pipe_length"))
        .args(args)
        .output()
        .expect("failed to execute binary");

    assert!(output.status.success(), "binary exited with error: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).expect("stdout is not valid UTF-8")
}

#[test]
fn test_cli_basic_file() {
    let output = run_pipe_length(&["--file", &fixtures::path("basic.csv")]);
    assert!(output.contains("Pipes loaded: 3"));
    assert!(output.contains("Total length: 350.75 ft"));
}

#[test]
fn test_cli_three_pipes_file() {
    let output = run_pipe_length(&["--file", &fixtures::path("three_pipes.csv")]);
    assert!(output.contains("Pipes loaded: 3"));
    assert!(output.contains("Total length: 600.00 ft"));
}

#[test]
fn test_cli_five_pipes_file() {
    let output = run_pipe_length(&["--file", &fixtures::path("five_pipes.csv")]);
    assert!(output.contains("Pipes loaded: 5"));
    assert!(output.contains("Total length: 1500.00 ft"));
}

#[test]
fn test_cli_zero_length_file() {
    let output = run_pipe_length(&["--file", &fixtures::path("zero_length.csv")]);
    assert!(output.contains("Pipes loaded: 1"));
    assert!(output.contains("Total length: 0.00 ft"));
}

#[test]
fn test_cli_negative_length_file() {
    let output = run_pipe_length(&["--file", &fixtures::path("negative_length.csv")]);
    assert!(output.contains("Pipes loaded: 2"));
    assert!(output.contains("Total length: 50.00 ft"));
}

#[test]
fn test_cli_float_precision_file() {
    let output = run_pipe_length(&["--file", &fixtures::path("float_precision.csv")]);
    assert!(output.contains("Pipes loaded: 3"));
    assert!(output.contains("Total length: 0.60 ft"));
}

#[test]
fn test_cli_missing_file() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_pipe_length"))
        .args(&["--file", "tests/fixtures/nonexistent.csv"])
        .output()
        .expect("failed to execute binary");
    assert!(!output.status.success());
}

#[test]
fn test_cli_missing_column_file() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_pipe_length"))
        .args(&["--file", &fixtures::path("missing_column.csv")])
        .output()
        .expect("failed to execute binary");
    assert!(!output.status.success());
}

#[test]
fn test_cli_invalid_number_file() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_pipe_length"))
        .args(&["--file", &fixtures::path("invalid_number.csv")])
        .output()
        .expect("failed to execute binary");
    assert!(!output.status.success());
}

#[test]
fn test_cli_stdin() {
    let csv = "pipe_no,length_ft,start_node_no,end_node_no,internal_diameter_in\n\
               P001,100.0,1,2,10.0\n\
               P002,200.0,2,3,8.0\n";
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_pipe_length"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("failed to execute binary");

    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(csv.as_bytes())
        .expect("failed to write stdin");

    let output = child.wait_with_output().expect("failed to wait on binary");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Pipes loaded: 2"));
    assert!(stdout.contains("Total length: 300.00 ft"));
}

#[test]
fn test_cli_json_output_format() {
    let output = run_pipe_length(&["--file", &fixtures::path("basic.csv"), "--json"]);
    // Verify JSON-like structure is present
    assert!(output.contains("{"));
    assert!(output.contains("}"));
    assert!(output.contains("\"pipe_count\""));
    assert!(output.contains("\"total_length_ft\""));
    assert!(output.contains("\"pipes\""));
}

// ── Node integration tests ──────────────────────────────────────────

#[test]
fn test_load_nodes_from_file() {
    let nodes = load_nodes_from_file(&fixtures::path("nodes.csv")).unwrap();
    assert_eq!(nodes.len(), 6);
    assert_eq!(nodes[0].node_no, "1");
    assert_eq!(nodes[0].elevation, 100.0);
    assert!(nodes[0].is_source);
    assert!(nodes[0].output_flow_gpm.is_none());

    assert_eq!(nodes[1].node_no, "2");
    assert_eq!(nodes[1].elevation, 95.0);
    assert!(!nodes[1].is_source);
    assert_eq!(nodes[1].output_flow_gpm, Some(50.0));

    assert_eq!(nodes[5].node_no, "6");
    assert_eq!(nodes[5].elevation, 75.0);
    assert!(!nodes[5].is_source);
    assert!(nodes[5].output_flow_gpm.is_none());
}

#[test]
fn test_load_nodes_from_reader() {
    let csv = "node_no,elevation,is_source,output_flow_gpm\n\
               1,100.0,true,\n\
               2,95.0,false,50.0\n\
               3,90.0,false,30.0\n";
    let nodes = load_nodes_from_reader(csv.as_bytes()).unwrap();
    assert_eq!(nodes.len(), 3);
    assert_eq!(nodes[0].node_no, "1");
    assert_eq!(nodes[0].elevation, 100.0);
    assert!(nodes[0].is_source);
    assert!(nodes[0].output_flow_gpm.is_none());

    assert_eq!(nodes[1].node_no, "2");
    assert_eq!(nodes[1].output_flow_gpm, Some(50.0));

    assert_eq!(nodes[2].node_no, "3");
    assert_eq!(nodes[2].output_flow_gpm, Some(30.0));
}

#[test]
fn test_load_nodes_missing_column() {
    let result = load_nodes_from_file(&fixtures::path("missing_column.csv"));
    assert!(result.is_err());
}

#[test]
fn test_load_nodes_invalid_number() {
    let result = load_nodes_from_file(&fixtures::path("invalid_number.csv"));
    assert!(result.is_err());
}

#[test]
fn test_load_nodes_nonexistent_file() {
    let result = load_nodes_from_file("tests/fixtures/nonexistent_nodes.csv");
    assert!(result.is_err());
}

#[test]
fn test_elevation_change_integration() {
    let nodes = load_nodes_from_file(&fixtures::path("nodes.csv")).unwrap();
    let change = elevation_change(&nodes).unwrap();
    // max=100.0, min=75.0, change=25.0
    assert!((change - 25.0).abs() < f64::EPSILON);
}

#[test]
fn test_elevation_change_empty_nodes() {
    let nodes: Vec<Node> = vec![];
    let result = elevation_change(&nodes);
    assert!(result.is_err());
}

#[test]
fn test_find_source_integration() {
    let nodes = load_nodes_from_file(&fixtures::path("nodes.csv")).unwrap();
    let source = find_source(&nodes).unwrap();
    assert_eq!(source.node_no, "1");
    assert!(source.is_source);
}

#[test]
fn test_find_output_nodes_integration() {
    let nodes = load_nodes_from_file(&fixtures::path("nodes.csv")).unwrap();
    let output_nodes = find_output_nodes(&nodes);
    assert_eq!(output_nodes.len(), 3);
    assert_eq!(output_nodes[0].node_no, "2");
    assert_eq!(output_nodes[1].node_no, "3");
    assert_eq!(output_nodes[2].node_no, "5");
}

#[test]
fn test_cli_with_nodes() {
    let output = run_pipe_length(&["--file", &fixtures::path("basic.csv"), "--nodes", &fixtures::path("nodes.csv")]);
    assert!(output.contains("Pipes loaded: 3"));
    assert!(output.contains("Total length: 350.75 ft"));
    assert!(output.contains("Nodes loaded: 6"));
    assert!(output.contains("Source node: 1"));
    assert!(output.contains("Output nodes:"));
    assert!(output.contains("Elevation change: 25.00 ft"));
}

#[test]
fn test_cli_nodes_only() {
    let output = run_pipe_length(&["--nodes", &fixtures::path("nodes.csv")]);
    assert!(output.contains("Nodes loaded: 6"));
    assert!(output.contains("Source node: 1"));
    assert!(output.contains("Elevation change: 25.00 ft"));
}
