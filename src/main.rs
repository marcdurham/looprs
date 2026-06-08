use std::path::Path;

use clap::Parser;
use pipe_length::{load_pipes_from_file, load_pipes_from_stdin, total_length};

/// CLI arguments parsed with clap.
#[derive(clap::Parser)]
#[command(name = "pipe_length")]
#[command(about = "Calculate total pipe length from a CSV file or stdin")]
struct Cli {
    /// Path to the CSV file (reads from stdin if not provided)
    #[arg(short, long)]
    file: Option<String>,
    /// Output results as JSON
    #[arg(long)]
    json: bool,
}

fn main() {
    let cli = Cli::parse();

    let pipes = match &cli.file {
        Some(path) => {
            if Path::new(path).exists() {
                match load_pipes_from_file(path) {
                    Ok(p) => p,
                    Err(e) => {
                        eprintln!("Error reading file '{}': {}", path, e);
                        std::process::exit(1);
                    }
                }
            } else {
                eprintln!("Error: file '{}' does not exist", path);
                std::process::exit(1);
            }
        }
        None => match load_pipes_from_stdin() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Error reading stdin: {}", e);
                std::process::exit(1);
            }
        },
    };

    let total = total_length(&pipes);

    if cli.json {
        let json_output = serde_json_output(&pipes, total);
        println!("{}", json_output);
    } else {
        println!("Pipes loaded: {}", pipes.len());
        println!("Total length: {:.2} ft", total);
    }
}

/// Simple JSON output without external dependencies.
fn serde_json_output(pipes: &[pipe_length::Pipe], total: f64) -> String {
    let mut json = String::from("{\n");
    json.push_str(&format!("  \"pipe_count\": {},\n", pipes.len()));
    json.push_str(&format!("  \"total_length_ft\": {:.2},\n", total));
    json.push_str("  \"pipes\": [\n");
    for (i, p) in pipes.iter().enumerate() {
        json.push_str(&format!(
            "    {{\"pipe_no\": \"{}\", \"length_ft\": {}, \"start_node_no\": \"{}\", \"end_node_no\": \"{}\", \"internal_diameter_in\": {}}}",
            p.pipe_no, p.length_ft, p.start_node_no, p.end_node_no, p.internal_diameter_in
        ));
        if i < pipes.len() - 1 {
            json.push(',');
        }
        json.push('\n');
    }
    json.push_str("  ]\n");
    json.push_str("}\n");
    json
}
