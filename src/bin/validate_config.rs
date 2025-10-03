// src/bin/validate_config.rs
// A simple binary to test configuration validation

use clap::Parser;
use std::path::PathBuf;
use TextBlaster::config_validation::{print_validation_results, validate_config_file};
use TextBlaster::error::Result;

#[derive(Parser, Debug)]
#[command(name = "validate_config")]
#[command(about = "Validates a TextBlaster pipeline configuration file")]
struct Args {
    /// Path to the pipeline configuration YAML file
    #[arg(value_name = "FILE")]
    config_file: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();

    println!("Validating configuration file: {}", args.config_file.display());
    
    match validate_config_file(&args.config_file) {
        Ok((_, issues)) => {
            print_validation_results(&issues);
            
            // Exit with error code if there are errors
            if issues.iter().any(|i| i.severity == TextBlaster::config_validation::ValidationSeverity::Error) {
                std::process::exit(1);
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("Failed to validate configuration: {}", e);
            std::process::exit(1);
        }
    }
}