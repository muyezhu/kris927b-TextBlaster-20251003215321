// src/config.rs
use crate::error::{PipelineError, Result};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs; // For reading the file
use std::path::Path; // For path handling // Assuming these are your error types

// Keep existing config
#[derive(Deserialize, Debug, Clone)]
pub struct ParquetInputConfig {
    pub path: String,              // Path to the Parquet file or directory
    pub text_column: String,       // Name of the column containing the main text
    pub id_column: Option<String>, // Optional: Name of a column to use as document ID
    // Add other column mappings as needed (e.g., for metadata)
    pub batch_size: Option<usize>, // Optional: Arrow batch size for reading
}

// --- Pipeline Configuration ---

/// Represents the overall pipeline configuration read from YAML.
#[derive(Deserialize, Debug, Clone)]
pub struct PipelineConfig {
    pub pipeline: Vec<StepConfig>,
}

impl PipelineConfig {
    /// Validates the entire pipeline configuration.
    pub fn validate(&self) -> Result<()> {
        for (i, step) in self.pipeline.iter().enumerate() {
            step.validate().map_err(|e| {
                PipelineError::ConfigError(format!(
                    "Validation failed for step {} ({}): {}",
                    i,
                    step.name(),
                    e
                ))
            })?;
        }
        Ok(())
    }
}

/// Represents a single step in the processing pipeline.
/// Uses Serde's externally tagged enum representation.
#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type")] // The 'type' field in YAML determines which variant
pub enum StepConfig {
    C4QualityFilter(C4QualityParams),
    GopherRepetitionFilter(GopherRepetitionParams),
    GopherQualityFilter(GopherQualityParams),
    C4BadWordsFilter(C4BadWordsParams), // New
    LanguageDetectionFilter(LanguageDetectionParams),
    FineWebQualityFilter(FineWebQualityFilterParams), // Renamed and new params struct
    TokenCounter(TokenCounterParams),
    // Add other filter/step types here as needed
}

impl StepConfig {
    /// Returns a string slice representing the name of the step type.
    pub fn name(&self) -> &'static str {
        match self {
            StepConfig::C4QualityFilter(_) => "C4QualityFilter",
            StepConfig::GopherRepetitionFilter(_) => "GopherRepetitionFilter",
            StepConfig::GopherQualityFilter(_) => "GopherQualityFilter",
            StepConfig::C4BadWordsFilter(_) => "C4BadWordsFilter", // New
            StepConfig::LanguageDetectionFilter(_) => "LanguageDetectionFilter",
            StepConfig::FineWebQualityFilter(_) => "FineWebQualityFilter", // Renamed
            StepConfig::TokenCounter(_) => "TokenCounter", // Add cases for other StepConfig variants here
        }
    }

    /// Validates the parameters of the specific step.
    pub fn validate(&self) -> Result<()> {
        match self {
            StepConfig::C4QualityFilter(params) => params.validate(),
            StepConfig::GopherRepetitionFilter(params) => params.validate(),
            StepConfig::GopherQualityFilter(params) => params.validate(),
            StepConfig::C4BadWordsFilter(params) => params.validate(),
            StepConfig::LanguageDetectionFilter(params) => params.validate(),
            StepConfig::FineWebQualityFilter(params) => params.validate(),
            StepConfig::TokenCounter(params) => params.validate(),
        }
    }
}

/// Helper function for validation of optional float values.
fn validate_optional_ratio(value: Option<f64>, name: &str) -> Result<()> {
    if let Some(v) = value {
        if !(0.0..=1.0).contains(&v) {
            return Err(PipelineError::ConfigError(format!(
                "Parameter '{}' must be a ratio between 0.0 and 1.0, but got {}",
                name, v
            )));
        }
    }
    Ok(())
}

/// Parameters for the C4QualityFilter.
#[derive(Deserialize, Debug, Clone)]
pub struct C4QualityParams {
    pub split_paragraph: bool,
    pub remove_citations: bool,
    pub filter_no_terminal_punct: bool,
    pub min_num_sentences: usize,
    pub min_words_per_line: usize,
    pub max_word_length: usize,
    pub filter_lorem_ipsum: bool,
    pub filter_javascript: bool,
    pub filter_curly_bracket: bool,
    pub filter_policy: bool,
}

impl C4QualityParams {
    fn validate(&self) -> Result<()> {
        // No specific validation needed for these parameters yet.
        Ok(())
    }
}

/// Parameters for the GopherRepetitionFilter.
#[derive(Deserialize, Debug, Clone)]
pub struct GopherRepetitionParams {
    // Use Option<f64> for optional fields
    pub dup_line_frac: Option<f64>,
    pub dup_para_frac: Option<f64>,
    pub dup_line_char_frac: Option<f64>,
    pub dup_para_char_frac: Option<f64>,
    // Vec<(usize, f64)> represents lists like [[2, 0.2], [3, 0.18]] in YAML
    #[serde(default)] // Use default (empty vec) if not specified
    pub top_n_grams: Vec<(usize, f64)>,
    #[serde(default)]
    pub dup_n_grams: Vec<(usize, f64)>,
}

impl GopherRepetitionParams {
    fn validate(&self) -> Result<()> {
        validate_optional_ratio(self.dup_line_frac, "dup_line_frac")?;
        validate_optional_ratio(self.dup_para_frac, "dup_para_frac")?;
        validate_optional_ratio(self.dup_line_char_frac, "dup_line_char_frac")?;
        validate_optional_ratio(self.dup_para_char_frac, "dup_para_char_frac")?;

        for (n, ratio) in &self.top_n_grams {
            if !(0.0..=1.0).contains(ratio) {
                return Err(PipelineError::ConfigError(format!(
                    "Ratio for top_n_grams (n={}) must be between 0.0 and 1.0, but got {}",
                    n, ratio
                )));
            }
        }
        for (n, ratio) in &self.dup_n_grams {
            if !(0.0..=1.0).contains(ratio) {
                return Err(PipelineError::ConfigError(format!(
                    "Ratio for dup_n_grams (n={}) must be between 0.0 and 1.0, but got {}",
                    n, ratio
                )));
            }
        }
        Ok(())
    }
}

/// Parameters for the GopherQualityFilter.
#[derive(Deserialize, Debug, Clone)]
pub struct GopherQualityParams {
    // Use Option for optional fields
    pub min_doc_words: Option<usize>,
    pub max_doc_words: Option<usize>,
    pub min_avg_word_length: Option<f64>,
    pub max_avg_word_length: Option<f64>,
    pub max_symbol_word_ratio: Option<f64>,
    pub max_bullet_lines_ratio: Option<f64>,
    pub max_ellipsis_lines_ratio: Option<f64>,
    pub max_non_alpha_words_ratio: Option<f64>,
    pub min_stop_words: Option<usize>,
    // Optional list of stop words; if None, the filter's default will be used.
    pub stop_words: Option<Vec<String>>,
}

impl GopherQualityParams {
    fn validate(&self) -> Result<()> {
        validate_optional_ratio(self.max_symbol_word_ratio, "max_symbol_word_ratio")?;
        validate_optional_ratio(self.max_bullet_lines_ratio, "max_bullet_lines_ratio")?;
        validate_optional_ratio(self.max_ellipsis_lines_ratio, "max_ellipsis_lines_ratio")?;
        validate_optional_ratio(
            self.max_non_alpha_words_ratio,
            "max_non_alpha_words_ratio",
        )?;
        Ok(())
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct C4BadWordsParams {
    pub keep_fraction: f32,
    pub fail_on_missing_language: bool,
    pub seed: Option<u64>,
    pub default_language: String,
    #[serde(skip)] // This field will not be deserialized from YAML
    pub cache_base_path: Option<std::path::PathBuf>,
}

impl C4BadWordsParams {
    fn validate(&self) -> Result<()> {
        if !(0.0..=1.0).contains(&self.keep_fraction) {
            return Err(PipelineError::ConfigError(format!(
                "Parameter 'keep_fraction' must be between 0.0 and 1.0, but got {}",
                self.keep_fraction
            )));
        }
        Ok(())
    }
}

// Parameters for the LangaugeDetectionFilter
#[derive(Deserialize, Debug, Clone)]
pub struct LanguageDetectionParams {
    pub min_confidence: f64,
    pub allowed_languages: Vec<String>,
}

impl LanguageDetectionParams {
    fn validate(&self) -> Result<()> {
        if !(0.0..=1.0).contains(&self.min_confidence) {
            return Err(PipelineError::ConfigError(format!(
                "Parameter 'min_confidence' must be between 0.0 and 1.0, but got {}",
                self.min_confidence
            )));
        }
        if self.allowed_languages.is_empty() {
            return Err(PipelineError::ConfigError(
                "Parameter 'allowed_languages' cannot be empty.".to_string(),
            ));
        }
        Ok(())
    }
}

// Parameters for the FineWebQualityFilter (new filter based on Python logic).
#[derive(Deserialize, Debug, Clone, Default)] // Added Default for easier construction in worker
pub struct FineWebQualityFilterParams {
    pub line_punct_thr: f64,
    pub line_punct_exclude_zero: bool,
    pub stop_chars: Option<HashSet<char>>, // Will be converted to HashSet<char> in setup
    pub short_line_thr: f64,
    pub short_line_length: usize, // serde will handle u64 -> usize if value fits
    pub char_duplicates_ratio: f64,
    pub new_line_ratio: f64,
    // pub language: String,
}

impl FineWebQualityFilterParams {
    fn validate(&self) -> Result<()> {
        if !(0.0..=1.0).contains(&self.line_punct_thr) {
            return Err(PipelineError::ConfigError(format!(
                "Parameter 'line_punct_thr' must be between 0.0 and 1.0, but got {}",
                self.line_punct_thr
            )));
        }
        if !(0.0..=1.0).contains(&self.short_line_thr) {
            return Err(PipelineError::ConfigError(format!(
                "Parameter 'short_line_thr' must be between 0.0 and 1.0, but got {}",
                self.short_line_thr
            )));
        }
        if !(0.0..=1.0).contains(&self.char_duplicates_ratio) {
            return Err(PipelineError::ConfigError(format!(
                "Parameter 'char_duplicates_ratio' must be between 0.0 and 1.0, but got {}",
                self.char_duplicates_ratio
            )));
        }
        if !(0.0..=1.0).contains(&self.new_line_ratio) {
            return Err(PipelineError::ConfigError(format!(
                "Parameter 'new_line_ratio' must be between 0.0 and 1.0, but got {}",
                self.new_line_ratio
            )));
        }
        Ok(())
    }
}

// Parameters for the TokenCounter
#[derive(Deserialize, Debug, Clone)]
pub struct TokenCounterParams {
    pub tokenizer_name: String,
}

impl TokenCounterParams {
    fn validate(&self) -> Result<()> {
        // No specific validation needed for the tokenizer name as it's checked at runtime.
        Ok(())
    }
}

// {{ Add the new function to load pipeline configuration }}
/// Loads, parses, and validates the pipeline configuration YAML file.
pub fn load_pipeline_config<P: AsRef<Path>>(config_path: P) -> Result<PipelineConfig> {
    let path_ref = config_path.as_ref();
    let config_content = fs::read_to_string(path_ref).map_err(|e| {
        PipelineError::ConfigError(format!(
            "Failed to read pipeline config file '{}': {}",
            path_ref.display(),
            e
        ))
    })?;

    // Deserialize first, then validate.
    let pipeline_config: PipelineConfig = serde_yaml::from_str(&config_content).map_err(|e| {
        PipelineError::ConfigError(format!(
            "Failed to parse pipeline config YAML from '{}': {}",
            path_ref.display(),
            e
        ))
    })?;

    // Perform logical validation.
    pipeline_config.validate()?;

    Ok(pipeline_config)
}

// {{ Add unit tests for load_pipeline_config }}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    // Helper to create a temporary config file with given content
    fn create_temp_config_file(content: &str) -> NamedTempFile {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "{}", content).expect("Failed to write to temp file");
        temp_file
    }

    #[test]
    fn test_load_valid_config() {
        let yaml_content = r#"
pipeline:
  - type: C4QualityFilter
    split_paragraph: false
    remove_citations: true
    filter_no_terminal_punct: true
    min_num_sentences: 5
    min_words_per_line: 3
    max_word_length: 15
    filter_lorem_ipsum: true
    filter_javascript: true
    filter_curly_bracket: true
    filter_policy: true
  - type: GopherRepetitionFilter
    dup_line_frac: 0.20
    top_n_grams: [[2, 0.2], [3, 0.18]]
        "#;
        let temp_file = create_temp_config_file(yaml_content);
        let config_result = load_pipeline_config(temp_file.path());

        assert!(
            config_result.is_ok(),
            "Should load valid config: {:?}",
            config_result.err()
        );
        let config = config_result.unwrap();
        assert_eq!(config.pipeline.len(), 2);
        match &config.pipeline[0] {
            StepConfig::C4QualityFilter(params) => {
                assert_eq!(params.min_num_sentences, 5);
            }
            _ => panic!("Expected C4QualityFilter"),
        }
        match &config.pipeline[1] {
            StepConfig::GopherRepetitionFilter(params) => {
                assert_eq!(params.dup_line_frac, Some(0.20));
                assert_eq!(params.top_n_grams.len(), 2);
            }
            _ => panic!("Expected GopherRepetitionFilter"),
        }
    }

    #[test]
    fn test_load_config_file_not_found() {
        let result = load_pipeline_config("non_existent_config.yaml");
        assert!(result.is_err());
        match result.err().unwrap() {
            PipelineError::ConfigError(msg) => {
                assert!(msg.contains("Failed to read pipeline config file"));
                assert!(msg.contains("non_existent_config.yaml"));
            }
            _ => panic!("Expected ConfigError for non-existent file"),
        }
    }

    #[test]
    fn test_load_invalid_yaml_syntax() {
        let yaml_content = r#"
pipeline:
  - type: C4QualityFilter
    min_sentences: 5
  - type: GopherRepetitionFilter
    dup_line_frac: 0.20 # Missing colon after this line would make it invalid
    top_n_grams [[2, 0.2], [3, 0.18]] 
        "#; // Invalid: top_n_grams has no colon and value is not properly indented/formatted
        let temp_file = create_temp_config_file(yaml_content);
        let result = load_pipeline_config(temp_file.path());

        assert!(result.is_err(), "Should fail for invalid YAML syntax");
        match result.err().unwrap() {
            PipelineError::ConfigError(msg) => {
                assert!(msg.contains("Failed to parse pipeline config YAML"));
            }
            _ => panic!("Expected ConfigError for invalid YAML syntax"),
        }
    }

    #[test]
    fn test_load_yaml_unknown_step_type() {
        let yaml_content = r#"
pipeline:
  - type: UnknownFilterType 
    some_param: 123
        "#;
        let temp_file = create_temp_config_file(yaml_content);
        let result = load_pipeline_config(temp_file.path());

        assert!(result.is_err(), "Should fail for unknown step type");
        match result.err().unwrap() {
            PipelineError::ConfigError(msg) => {
                assert!(msg.contains("Failed to parse pipeline config YAML"));
                // Serde_yaml error for unknown enum variant might include something like:
                // "unknown variant `UnknownFilterType`, expected one of `C4QualityFilter`, `GopherRepetitionFilter`, `GopherQualityFilter`"
                assert!(msg.contains("UnknownFilterType") || msg.contains("unknown variant"));
            }
            _ => panic!("Expected ConfigError for unknown step type"),
        }
    }

    #[test]
    fn test_load_yaml_missing_pipeline_field() {
        let yaml_content = r#"
# 'pipeline:' field is missing
steps: 
  - type: C4QualityFilter
    min_sentences: 1
    min_words_per_sentence: 1
    max_word_length: 1
        "#;
        let temp_file = create_temp_config_file(yaml_content);
        let result = load_pipeline_config(temp_file.path());
        assert!(result.is_err());
        match result.err().unwrap() {
            PipelineError::ConfigError(msg) => {
                assert!(msg.contains("Failed to parse pipeline config YAML"));
                // Serde usually reports missing fields clearly
                assert!(msg.contains("missing field `pipeline`"));
            }
            _ => panic!("Expected ConfigError for missing 'pipeline' field"),
        }
    }

    #[test]
    fn test_load_empty_pipeline_is_valid() {
        let yaml_content = r#"
pipeline: []
        "#;
        let temp_file = create_temp_config_file(yaml_content);
        let config_result = load_pipeline_config(temp_file.path());
        assert!(
            config_result.is_ok(),
            "Should load valid config with empty pipeline"
        );
        let config = config_result.unwrap();
        assert!(config.pipeline.is_empty());
    }

    #[test]
    fn test_invalid_ratio_in_gopher_repetition_filter() {
        let yaml_content = r#"
pipeline:
  - type: GopherRepetitionFilter
    dup_line_frac: 1.5 # Invalid ratio
        "#;
        let temp_file = create_temp_config_file(yaml_content);
        let result = load_pipeline_config(temp_file.path());
        assert!(result.is_err());
        match result.err().unwrap() {
            PipelineError::ConfigError(msg) => {
                assert!(msg.contains("Validation failed for step 0 (GopherRepetitionFilter)"));
                assert!(msg.contains("must be a ratio between 0.0 and 1.0"));
            }
            _ => panic!("Expected ConfigError for invalid ratio"),
        }
    }

    #[test]
    fn test_invalid_ratio_in_gopher_quality_filter() {
        let yaml_content = r#"
pipeline:
  - type: GopherQualityFilter
    max_symbol_word_ratio: -0.1 # Invalid ratio
        "#;
        let temp_file = create_temp_config_file(yaml_content);
        let result = load_pipeline_config(temp_file.path());
        assert!(result.is_err());
        match result.err().unwrap() {
            PipelineError::ConfigError(msg) => {
                assert!(msg.contains("Validation failed for step 0 (GopherQualityFilter)"));
                assert!(msg.contains("must be a ratio between 0.0 and 1.0"));
            }
            _ => panic!("Expected ConfigError for invalid ratio"),
        }
    }

    #[test]
    fn test_invalid_confidence_in_language_detection() {
        let yaml_content = r#"
pipeline:
  - type: LanguageDetectionFilter
    min_confidence: 1.01
    allowed_languages: ["en", "fr"]
        "#;
        let temp_file = create_temp_config_file(yaml_content);
        let result = load_pipeline_config(temp_file.path());
        assert!(result.is_err());
        match result.err().unwrap() {
            PipelineError::ConfigError(msg) => {
                assert!(msg.contains("Validation failed for step 0 (LanguageDetectionFilter)"));
                assert!(msg.contains("must be between 0.0 and 1.0"));
            }
            _ => panic!("Expected ConfigError for invalid confidence"),
        }
    }

    #[test]
    fn test_empty_allowed_languages_in_language_detection() {
        let yaml_content = r#"
pipeline:
  - type: LanguageDetectionFilter
    min_confidence: 0.8
    allowed_languages: [] # Invalid empty list
        "#;
        let temp_file = create_temp_config_file(yaml_content);
        let result = load_pipeline_config(temp_file.path());
        assert!(result.is_err());
        match result.err().unwrap() {
            PipelineError::ConfigError(msg) => {
                assert!(msg.contains("Validation failed for step 0 (LanguageDetectionFilter)"));
                assert!(msg.contains("cannot be empty"));
            }
            _ => panic!("Expected ConfigError for empty allowed languages"),
        }
    }
}
