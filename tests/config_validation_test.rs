use TextBlaster::config_validation::{validate_config_file, ValidationSeverity};
use std::path::Path;

#[test]
fn test_validate_valid_config() {
    let config_path = Path::new("tests/config/test_pipeline_config.yaml");
    let result = validate_config_file(config_path);
    
    assert!(result.is_ok(), "Valid config should pass validation");
    let (_, issues) = result.unwrap();
    
    // Should have no errors
    let errors: Vec<_> = issues.iter()
        .filter(|i| i.severity == ValidationSeverity::Error)
        .collect();
    assert_eq!(errors.len(), 0, "Valid config should have no errors");
}

#[test]
fn test_validate_invalid_config() {
    let config_path = Path::new("tests/config/invalid_pipeline_config.yaml");
    let result = validate_config_file(config_path);
    
    // Should fail with errors
    assert!(result.is_err(), "Invalid config should fail validation");
    
    // Extract the error message
    if let Err(e) = result {
        let error_str = e.to_string();
        assert!(error_str.contains("validation failed"), "Error should mention validation failure");
    }
}

#[test]
fn test_validate_empty_pipeline() {
    use std::io::Write;
    use tempfile::NamedTempFile;
    
    let yaml_content = r#"
pipeline: []
"#;
    
    let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
    writeln!(temp_file, "{}", yaml_content).expect("Failed to write to temp file");
    
    let result = validate_config_file(temp_file.path());
    assert!(result.is_ok(), "Empty pipeline should be valid (with warnings)");
    
    let (_, issues) = result.unwrap();
    
    // Should have a warning about empty pipeline
    let warnings: Vec<_> = issues.iter()
        .filter(|i| i.severity == ValidationSeverity::Warning)
        .collect();
    assert!(!warnings.is_empty(), "Empty pipeline should generate a warning");
    assert!(warnings[0].message.contains("empty"), "Warning should mention empty pipeline");
}

#[test]
fn test_validate_duplicate_steps() {
    use std::io::Write;
    use tempfile::NamedTempFile;
    
    let yaml_content = r#"
pipeline:
  - type: LanguageDetectionFilter
    min_confidence: 0.8
    allowed_languages: ["en"]
    
  - type: LanguageDetectionFilter
    min_confidence: 0.9
    allowed_languages: ["es"]
"#;
    
    let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
    writeln!(temp_file, "{}", yaml_content).expect("Failed to write to temp file");
    
    let result = validate_config_file(temp_file.path());
    assert!(result.is_ok(), "Duplicate steps should be valid (with warnings)");
    
    let (_, issues) = result.unwrap();
    
    // Should have a warning about duplicate steps
    let warnings: Vec<_> = issues.iter()
        .filter(|i| i.severity == ValidationSeverity::Warning && i.message.contains("appears"))
        .collect();
    assert!(!warnings.is_empty(), "Duplicate steps should generate a warning");
}

#[test]
fn test_validate_ordering_issues() {
    use std::io::Write;
    use tempfile::NamedTempFile;
    
    let yaml_content = r#"
pipeline:
  - type: GopherQualityFilter
    min_doc_words: 50
    max_doc_words: 1000
    min_avg_word_length: 3.0
    max_avg_word_length: 10.0
    
  - type: LanguageDetectionFilter
    min_confidence: 0.8
    allowed_languages: ["en"]
"#;
    
    let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
    writeln!(temp_file, "{}", yaml_content).expect("Failed to write to temp file");
    
    let result = validate_config_file(temp_file.path());
    assert!(result.is_ok(), "Ordering issues should be valid (with warnings)");
    
    let (_, issues) = result.unwrap();
    
    // Should have a warning about ordering
    let warnings: Vec<_> = issues.iter()
        .filter(|i| i.severity == ValidationSeverity::Warning && i.message.contains("before"))
        .collect();
    assert!(!warnings.is_empty(), "Ordering issues should generate a warning");
}

#[test]
fn test_validate_nonexistent_file() {
    let config_path = Path::new("tests/config/nonexistent.yaml");
    let result = validate_config_file(config_path);
    
    assert!(result.is_err(), "Nonexistent file should fail");
    if let Err(e) = result {
        let error_str = e.to_string();
        assert!(error_str.contains("Failed to read"), "Error should mention file reading failure");
    }
}

#[test]
fn test_validate_malformed_yaml() {
    use std::io::Write;
    use tempfile::NamedTempFile;
    
    let yaml_content = r#"
pipeline:
  - type: C4QualityFilter
    min_sentences: 5
    invalid yaml here without proper formatting
"#;
    
    let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
    writeln!(temp_file, "{}", yaml_content).expect("Failed to write to temp file");
    
    let result = validate_config_file(temp_file.path());
    assert!(result.is_err(), "Malformed YAML should fail");
    
    if let Err(e) = result {
        let error_str = e.to_string();
        assert!(error_str.contains("Failed to parse"), "Error should mention parsing failure");
    }
}