// src/config_validation.rs
use crate::config::*;
use crate::error::{PipelineError, Result};
use std::collections::HashSet;
use std::path::Path;
use tracing::{debug, error, info, warn};

/// Represents the result of a validation check
#[derive(Debug, Clone)]
pub struct ValidationIssue {
    pub severity: ValidationSeverity,
    pub message: String,
    pub step_index: Option<usize>,
    pub step_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValidationSeverity {
    Error,   // Fatal issue that prevents pipeline execution
    Warning, // Non-fatal issue that might cause unexpected behavior
    Info,    // Informational message
}

/// Validates the entire pipeline configuration
pub fn validate_pipeline_config(config: &PipelineConfig) -> Result<Vec<ValidationIssue>> {
    let mut issues = Vec::new();
    
    info!("Starting pipeline configuration validation...");
    
    // Check if pipeline is empty
    if config.pipeline.is_empty() {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Warning,
            message: "Pipeline is empty - no processing steps defined".to_string(),
            step_index: None,
            step_type: None,
        });
    }
    
    // Validate each step
    for (index, step) in config.pipeline.iter().enumerate() {
        debug!("Validating step {} ({})", index, step.name());
        let step_issues = validate_step(step, index);
        issues.extend(step_issues);
    }
    
    // Validate pipeline-level logical constraints
    let logical_issues = validate_logical_constraints(&config.pipeline);
    issues.extend(logical_issues);
    
    // Check for errors
    let error_count = issues.iter().filter(|i| i.severity == ValidationSeverity::Error).count();
    if error_count > 0 {
        error!("Found {} validation errors", error_count);
        return Err(PipelineError::ConfigError(
            format!("Configuration validation failed with {} errors", error_count)
        ));
    }
    
    let warning_count = issues.iter().filter(|i| i.severity == ValidationSeverity::Warning).count();
    if warning_count > 0 {
        warn!("Found {} validation warnings", warning_count);
    }
    
    info!("Configuration validation completed successfully");
    Ok(issues)
}

/// Validates a single pipeline step
fn validate_step(step: &StepConfig, index: usize) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let step_type = step.name().to_string();
    
    match step {
        StepConfig::C4QualityFilter(params) => {
            issues.extend(validate_c4_quality_filter(params, index, &step_type));
        }
        StepConfig::GopherRepetitionFilter(params) => {
            issues.extend(validate_gopher_repetition_filter(params, index, &step_type));
        }
        StepConfig::GopherQualityFilter(params) => {
            issues.extend(validate_gopher_quality_filter(params, index, &step_type));
        }
        StepConfig::C4BadWordsFilter(params) => {
            issues.extend(validate_c4_bad_words_filter(params, index, &step_type));
        }
        StepConfig::LanguageDetectionFilter(params) => {
            issues.extend(validate_language_detection_filter(params, index, &step_type));
        }
        StepConfig::FineWebQualityFilter(params) => {
            issues.extend(validate_fineweb_quality_filter(params, index, &step_type));
        }
        StepConfig::TokenCounter(params) => {
            issues.extend(validate_token_counter(params, index, &step_type));
        }
    }
    
    issues
}

/// Validates C4QualityFilter parameters
fn validate_c4_quality_filter(params: &C4QualityParams, index: usize, step_type: &str) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    
    if params.min_num_sentences == 0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Warning,
            message: "min_num_sentences is 0, this will not filter any documents".to_string(),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    if params.min_words_per_line == 0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Warning,
            message: "min_words_per_line is 0, this will not filter any lines".to_string(),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    if params.max_word_length < 5 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: format!("max_word_length ({}) is too small, many valid words will be filtered", params.max_word_length),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    issues
}

/// Validates GopherRepetitionFilter parameters
fn validate_gopher_repetition_filter(params: &GopherRepetitionParams, index: usize, step_type: &str) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    
    // Validate fraction values
    let fractions = [
        ("dup_line_frac", params.dup_line_frac),
        ("dup_para_frac", params.dup_para_frac),
        ("dup_line_char_frac", params.dup_line_char_frac),
        ("dup_para_char_frac", params.dup_para_char_frac),
    ];
    
    for (name, value) in fractions {
        if let Some(val) = value {
            if val < 0.0 || val > 1.0 {
                issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    message: format!("{} must be between 0.0 and 1.0, got {}", name, val),
                    step_index: Some(index),
                    step_type: Some(step_type.to_string()),
                });
            }
        }
    }
    
    // Validate n-gram configurations
    for (n, threshold) in &params.top_n_grams {
        if *n == 0 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                message: "n-gram size cannot be 0 in top_n_grams".to_string(),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
        if *threshold < 0.0 || *threshold > 1.0 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                message: format!("n-gram threshold must be between 0.0 and 1.0, got {} for n={}", threshold, n),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
    }
    
    for (n, threshold) in &params.dup_n_grams {
        if *n == 0 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                message: "n-gram size cannot be 0 in dup_n_grams".to_string(),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
        if *threshold < 0.0 || *threshold > 1.0 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                message: format!("n-gram threshold must be between 0.0 and 1.0, got {} for n={}", threshold, n),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
    }
    
    issues
}

/// Validates GopherQualityFilter parameters
fn validate_gopher_quality_filter(params: &GopherQualityParams, index: usize, step_type: &str) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    
    // Validate word count ranges
    if let (Some(min), Some(max)) = (params.min_doc_words, params.max_doc_words) {
        if min > max {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                message: format!("min_doc_words ({}) is greater than max_doc_words ({})", min, max),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
    }
    
    // Validate average word length ranges
    if let (Some(min), Some(max)) = (params.min_avg_word_length, params.max_avg_word_length) {
        if min > max {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                message: format!("min_avg_word_length ({}) is greater than max_avg_word_length ({})", min, max),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
        if min < 1.0 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                message: format!("min_avg_word_length ({}) is less than 1.0", min),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
    }
    
    // Validate ratio parameters
    let ratios = [
        ("max_symbol_word_ratio", params.max_symbol_word_ratio),
        ("max_bullet_lines_ratio", params.max_bullet_lines_ratio),
        ("max_ellipsis_lines_ratio", params.max_ellipsis_lines_ratio),
        ("max_non_alpha_words_ratio", params.max_non_alpha_words_ratio),
    ];
    
    for (name, value) in ratios {
        if let Some(val) = value {
            if val < 0.0 || val > 1.0 {
                issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    message: format!("{} must be between 0.0 and 1.0, got {}", name, val),
                    step_index: Some(index),
                    step_type: Some(step_type.to_string()),
                });
            }
        }
    }
    
    // Validate stop words
    if let Some(stop_words) = &params.stop_words {
        if stop_words.is_empty() {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Warning,
                message: "stop_words list is empty, consider removing the parameter to use defaults".to_string(),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
    }
    
    issues
}

/// Validates C4BadWordsFilter parameters
fn validate_c4_bad_words_filter(params: &C4BadWordsParams, index: usize, step_type: &str) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    
    if params.keep_fraction < 0.0 || params.keep_fraction > 1.0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: format!("keep_fraction must be between 0.0 and 1.0, got {}", params.keep_fraction),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    if params.default_language.is_empty() {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: "default_language cannot be empty".to_string(),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    issues
}

/// Validates LanguageDetectionFilter parameters
fn validate_language_detection_filter(params: &LanguageDetectionParams, index: usize, step_type: &str) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    
    if params.min_confidence < 0.0 || params.min_confidence > 1.0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: format!("min_confidence must be between 0.0 and 1.0, got {}", params.min_confidence),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    if params.allowed_languages.is_empty() {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: "allowed_languages cannot be empty".to_string(),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    // Validate language codes (basic check for 2-3 letter codes)
    for lang in &params.allowed_languages {
        if lang.len() < 2 || lang.len() > 3 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Warning,
                message: format!("Language code '{}' seems invalid (expected 2-3 letter ISO code)", lang),
                step_index: Some(index),
                step_type: Some(step_type.to_string()),
            });
        }
    }
    
    issues
}

/// Validates FineWebQualityFilter parameters
fn validate_fineweb_quality_filter(params: &FineWebQualityFilterParams, index: usize, step_type: &str) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    
    if params.line_punct_thr < 0.0 || params.line_punct_thr > 1.0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: format!("line_punct_thr must be between 0.0 and 1.0, got {}", params.line_punct_thr),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    if params.short_line_thr < 0.0 || params.short_line_thr > 1.0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: format!("short_line_thr must be between 0.0 and 1.0, got {}", params.short_line_thr),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    if params.char_duplicates_ratio < 0.0 || params.char_duplicates_ratio > 1.0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: format!("char_duplicates_ratio must be between 0.0 and 1.0, got {}", params.char_duplicates_ratio),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    if params.new_line_ratio < 0.0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: format!("new_line_ratio must be >= 0.0, got {}", params.new_line_ratio),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    if params.short_line_length == 0 {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: "short_line_length cannot be 0".to_string(),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    issues
}

/// Validates TokenCounter parameters
fn validate_token_counter(params: &TokenCounterParams, index: usize, step_type: &str) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    
    if params.tokenizer_name.is_empty() {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            message: "tokenizer_name cannot be empty".to_string(),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    // List of known valid tokenizer names (can be extended)
    let valid_tokenizers = ["gpt2", "bert-base-uncased", "bert-base-cased", "roberta-base", "xlm-roberta-base"];
    if !valid_tokenizers.contains(&params.tokenizer_name.as_str()) {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Info,
            message: format!("tokenizer_name '{}' is not in the list of commonly used tokenizers. Make sure it's available.", params.tokenizer_name),
            step_index: Some(index),
            step_type: Some(step_type.to_string()),
        });
    }
    
    issues
}

/// Validates logical constraints across the entire pipeline
fn validate_logical_constraints(steps: &[StepConfig]) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    
    // Check for duplicate step types
    let mut step_counts = std::collections::HashMap::new();
    for (index, step) in steps.iter().enumerate() {
        let step_name = step.name();
        step_counts.entry(step_name).or_insert(Vec::new()).push(index);
    }
    
    for (step_name, indices) in step_counts {
        if indices.len() > 1 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Warning,
                message: format!("{} appears {} times in the pipeline at indices {:?}. Consider if this is intentional.", 
                    step_name, indices.len(), indices),
                step_index: None,
                step_type: Some(step_name.to_string()),
            });
        }
    }
    
    // Check for logical ordering issues
    let mut has_language_filter = false;
    let mut language_filter_index = 0;
    let mut has_language_dependent_filters = false;
    let mut language_dependent_indices = Vec::new();
    
    for (index, step) in steps.iter().enumerate() {
        match step {
            StepConfig::LanguageDetectionFilter(_) => {
                has_language_filter = true;
                language_filter_index = index;
            }
            StepConfig::C4BadWordsFilter(_) | StepConfig::GopherQualityFilter(_) => {
                has_language_dependent_filters = true;
                language_dependent_indices.push(index);
            }
            _ => {}
        }
    }
    
    if has_language_dependent_filters && has_language_filter {
        for idx in language_dependent_indices {
            if idx < language_filter_index {
                issues.push(ValidationIssue {
                    severity: ValidationSeverity::Warning,
                    message: format!("Language-dependent filter at index {} appears before LanguageDetectionFilter at index {}. Consider reordering.", idx, language_filter_index),
                    step_index: Some(idx),
                    step_type: None,
                });
            }
        }
    }
    
    // Check if TokenCounter is the last step (if present)
    if let Some(last_step) = steps.last() {
        if !matches!(last_step, StepConfig::TokenCounter(_)) {
            for (index, step) in steps.iter().enumerate() {
                if matches!(step, StepConfig::TokenCounter(_)) {
                    issues.push(ValidationIssue {
                        severity: ValidationSeverity::Info,
                        message: format!("TokenCounter at index {} is not the last step. Token counts might not reflect final document state.", index),
                        step_index: Some(index),
                        step_type: Some("TokenCounter".to_string()),
                    });
                    break;
                }
            }
        }
    }
    
    issues
}

/// Validates that a configuration file can be loaded and parsed
pub fn validate_config_file<P: AsRef<Path>>(config_path: P) -> Result<(PipelineConfig, Vec<ValidationIssue>)> {
    let config = crate::config::load_pipeline_config(&config_path)?;
    let issues = validate_pipeline_config(&config)?;
    Ok((config, issues))
}

/// Prints validation results to console
pub fn print_validation_results(issues: &[ValidationIssue]) {
    use colored::Colorize;
    
    if issues.is_empty() {
        println!("{}", "Γ£ô Configuration is valid with no issues".green().bold());
        return;
    }
    
    println!("\n{}", "Configuration Validation Results:".bold());
    println!("{}", "=".repeat(50));
    
    let errors: Vec<_> = issues.iter().filter(|i| i.severity == ValidationSeverity::Error).collect();
    let warnings: Vec<_> = issues.iter().filter(|i| i.severity == ValidationSeverity::Warning).collect();
    let infos: Vec<_> = issues.iter().filter(|i| i.severity == ValidationSeverity::Info).collect();
    
    if !errors.is_empty() {
        println!("\n{} {} found:", "Γ£ù".red().bold(), format!("{} Error(s)", errors.len()).red().bold());
        for issue in errors {
            print_issue(issue);
        }
    }
    
    if !warnings.is_empty() {
        println!("\n{} {} found:", "ΓÜá".yellow().bold(), format!("{} Warning(s)", warnings.len()).yellow().bold());
        for issue in warnings {
            print_issue(issue);
        }
    }
    
    if !infos.is_empty() {
        println!("\n{} {} found:", "Γä╣".blue().bold(), format!("{} Info message(s)", infos.len()).blue().bold());
        for issue in infos {
            print_issue(issue);
        }
    }
    
    println!("\n{}", "=".repeat(50));
    
    if !errors.is_empty() {
        println!("{}", "Γ£ù Validation failed due to errors".red().bold());
    } else if !warnings.is_empty() {
        println!("{}", "ΓÜá Validation passed with warnings".yellow().bold());
    } else {
        println!("{}", "Γ£ô Validation passed".green().bold());
    }
}

fn print_issue(issue: &ValidationIssue) {
    use colored::Colorize;
    
    let prefix = match issue.severity {
        ValidationSeverity::Error => "  ERROR:".red(),
        ValidationSeverity::Warning => "  WARN:".yellow(),
        ValidationSeverity::Info => "  INFO:".blue(),
    };
    
    let location = match (&issue.step_index, &issue.step_type) {
        (Some(idx), Some(typ)) => format!(" [Step {}: {}]", idx, typ).dimmed(),
        (Some(idx), None) => format!(" [Step {}]", idx).dimmed(),
        (None, Some(typ)) => format!(" [{}]", typ).dimmed(),
        (None, None) => "".to_string(),
    };
    
    println!("{} {}{}", prefix, issue.message, location);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_validate_empty_pipeline() {
        let config = PipelineConfig { pipeline: vec![] };
        let issues = validate_pipeline_config(&config).unwrap();
        
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].severity, ValidationSeverity::Warning);
        assert!(issues[0].message.contains("empty"));
    }
    
    #[test]
    fn test_validate_c4_quality_filter_errors() {
        let mut params = C4QualityParams {
            split_paragraph: false,
            remove_citations: true,
            filter_no_terminal_punct: true,
            min_num_sentences: 5,
            min_words_per_line: 3,
            max_word_length: 3, // Too small
            filter_lorem_ipsum: true,
            filter_javascript: true,
            filter_curly_bracket: true,
            filter_policy: true,
        };
        
        let config = PipelineConfig {
            pipeline: vec![StepConfig::C4QualityFilter(params)],
        };
        
        let result = validate_pipeline_config(&config);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_validate_valid_pipeline() {
        let config = PipelineConfig {
            pipeline: vec![
                StepConfig::LanguageDetectionFilter(LanguageDetectionParams {
                    min_confidence: 0.8,
                    allowed_languages: vec!["en".to_string(), "es".to_string()],
                }),
                StepConfig::C4QualityFilter(C4QualityParams {
                    split_paragraph: false,
                    remove_citations: true,
                    filter_no_terminal_punct: true,
                    min_num_sentences: 5,
                    min_words_per_line: 3,
                    max_word_length: 20,
                    filter_lorem_ipsum: true,
                    filter_javascript: true,
                    filter_curly_bracket: true,
                    filter_policy: true,
                }),
            ],
        };
        
        let issues = validate_pipeline_config(&config).unwrap();
        assert!(issues.iter().all(|i| i.severity != ValidationSeverity::Error));
    }
}