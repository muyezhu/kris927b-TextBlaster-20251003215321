use assert_cmd::prelude::*;
use std::process::Command;
use std::io::Write;
use tempfile::NamedTempFile;

fn write_temp_config(yaml: &str) -> NamedTempFile {
    let mut f = NamedTempFile::new().expect("create temp file");
    write!(f, "{}", yaml).expect("write yaml");
    f
}

#[test]
fn validate_config_flag_exits_success_on_valid_config() {
    let yaml = r#"
pipeline: []
"#;
    let file = write_temp_config(yaml);

    let mut cmd = Command::cargo_bin("worker").unwrap();
    cmd.arg("--pipeline-config")
        .arg(file.path())
        .arg("--validate-config");

    cmd.assert()
        .success();
}

#[test]
fn validate_config_flag_exits_failure_on_invalid_config() {
    // Invalid ratio in GopherRepetitionFilter
    let yaml = r#"
pipeline:
  - type: GopherRepetitionFilter
    dup_line_frac: 1.5
"#;
    let file = write_temp_config(yaml);

    let mut cmd = Command::cargo_bin("worker").unwrap();
    cmd.arg("--pipeline-config")
        .arg(file.path())
        .arg("--validate-config");

    cmd.assert()
        .failure();
}