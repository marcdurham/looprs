use std::path::Path;

use clap::Parser;
use pipe_length::{elevation_change, find_output_nodes, find_source, load_nodes_from_file, load_pipes_from_file, load_pipes_from_stdin, total_length};

/// CLI arguments parsed with clap.
#[derive(clap::Parser)]
#[command(name = "pipe_length")]
#[command(about = "Calculate total pipe length from a CSV file or stdin")]
struct Cli {
    /// Path to the CSV file (reads from stdin if not provided)
    #[arg(short, long)]
    file: Option<String>,
    /// Path to the nodes CSV file
    #[arg(long)]
    nodes: Option<String>,
    /// Output results as JSON
    #[arg(long)]
    json: bool,
}

fn main() {
    let cli = Cli::parse();

    // Load pipes if --file is provided, or from stdin if no --file and no --nodes
    let (pipes, total) = match &cli.file {
        Some(path) => {
            if Path::new(path).exists() {
                match load_pipes_from_file(path) {
                    Ok(p) => {
                        let t = total_length(&p);
                        (Some(p), Some(t))
                    }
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
        None => {
            // Only read from stdin if no --nodes flag is provided
            if cli.nodes.is_some() {
                (None, None)
            } else {
                match load_pipes_from_stdin() {
                    Ok(p) => {
                        let t = total_length(&p);
                        (Some(p), Some(t))
                    }
                    Err(e) => {
                        eprintln!("Error reading stdin: {}", e);
                        std::process::exit(1);
                    }
                }
            }
        }
    };

    // Print pipe results if pipes were loaded
    if let (Some(ref pipes), Some(total)) = (&pipes, total) {
        if cli.json {
            let json_output = serde_json_output(pipes, total);
            println!("{}", json_output);
        } else {
            println!("Pipes loaded: {}", pipes.len());
            println!("Total length: {:.2} ft", total);
        }
    }

    // Process nodes if provided
    if let Some(nodes_path) = &cli.nodes {
        match load_nodes_from_file(nodes_path) {
            Ok(nodes) => {
                println!("\nNodes loaded: {}", nodes.len());

                // Print source node
                if let Ok(source) = find_source(&nodes) {
                    println!("Source node: {} (elevation: {:.2})", source.node_no, source.elevation);
                }

                // Print output nodes
                let output_nodes = find_output_nodes(&nodes);
                if !output_nodes.is_empty() {
                    println!("\nOutput nodes:");
                    for node in &output_nodes {
                        println!("  Node {}: {:.2} gpm", node.node_no, node.output_flow_gpm.unwrap());
                    }
                }

                // Print elevation change
                if let Ok(change) = elevation_change(&nodes) {
                    let min_elev = nodes.iter().map(|n| n.elevation).fold(f64::INFINITY, f64::min);
                    let max_elev = nodes.iter().map(|n| n.elevation).fold(f64::NEG_INFINITY, f64::max);
                    println!("\nElevation change: {:.2} ft (from {:.2} to {:.2})", change, min_elev, max_elev);
                }
            }
            Err(e) => {
                eprintln!("Error reading nodes file '{}': {}", nodes_path, e);
                std::process::exit(1);
            }
        }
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
