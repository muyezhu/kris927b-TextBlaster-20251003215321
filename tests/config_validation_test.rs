use std::io::Write;
use tempfile::NamedTempFile;

use TextBlaster::config::load_pipeline_config;

fn base_valid_yaml() -> String {
    r#"
pipeline:
  - type: C4QualityFilter
    split_paragraph: true
    remove_citations: true
    filter_no_terminal_punct: true
    min_num_sentences: 5
    min_words_per_line: 3
    max_word_length: 15
    filter_lorem_ipsum: false
    filter_javascript: false
    filter_curly_bracket: false
    filter_policy: false
  - type: GopherRepetitionFilter
    dup_line_frac: 0.2
    dup_para_frac: 0.2
    dup_line_char_frac: 0.2
    dup_para_char_frac: 0.2
    top_n_grams: [[2, 0.2]]
    dup_n_grams: [[3, 0.2]]
  - type: GopherQualityFilter
    min_doc_words: 10
    max_doc_words: 100
    min_avg_word_length: 3.0
    max_avg_word_length: 10.0
    max_symbol_word_ratio: 0.2
    max_bullet_lines_ratio: 0.2
    max_ellipsis_lines_ratio: 0.2
    max_non_alpha_words_ratio: 0.2
    min_stop_words: 5
    stop_words: ["the", "and"]
  - type: C4BadWordsFilter
    keep_fraction: 0.5
    fail_on_missing_language: true
    seed: 42
    default_language: "en"
  - type: LanguageDetectionFilter
    min_confidence: 0.8
    allowed_languages: ["en", "fr"]
  - type: FineWebQualityFilter
    line_punct_thr: 0.5
    line_punct_exclude_zero: true
    stop_chars: [";", "."]
    short_line_thr: 0.5
    short_line_length: 5
    char_duplicates_ratio: 0.2
    new_line_ratio: 0.2
  - type: TokenCounter
    tokenizer_name: "gpt2"
"#
	.to_string()
}

fn write_temp_config(yaml: &str) -> NamedTempFile {
	let mut f = NamedTempFile::new().expect("create temp file");
	write!(f, "{}", yaml).expect("write yaml");
	f
}

#[test]
fn test_base_config_is_valid() {
	let f = write_temp_config(&base_valid_yaml());
	let result = load_pipeline_config(f.path());
	assert!(result.is_ok(), "Base config should be valid: {:?}", result.err());
}

// -------- C4QualityFilter --------

#[test]
fn test_c4quality_min_num_sentences_must_be_positive() {
	let yaml = base_valid_yaml().replacen("min_num_sentences: 5", "min_num_sentences: 0", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_c4quality_min_words_per_line_must_be_positive() {
	let yaml = base_valid_yaml().replacen("min_words_per_line: 3", "min_words_per_line: 0", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_c4quality_max_word_length_must_be_positive() {
	let yaml = base_valid_yaml().replacen("max_word_length: 15", "max_word_length: 0", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

// -------- GopherRepetitionFilter --------

#[test]
fn test_gopher_repetition_dup_line_frac_out_of_range() {
	let yaml = base_valid_yaml().replacen("dup_line_frac: 0.2", "dup_line_frac: 1.5", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_repetition_dup_para_frac_out_of_range() {
	let yaml = base_valid_yaml().replacen("dup_para_frac: 0.2", "dup_para_frac: -0.1", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_repetition_dup_line_char_frac_out_of_range() {
	let yaml = base_valid_yaml().replacen("dup_line_char_frac: 0.2", "dup_line_char_frac: 1.1", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_repetition_dup_para_char_frac_out_of_range() {
	let yaml = base_valid_yaml().replacen("dup_para_char_frac: 0.2", "dup_para_char_frac: -0.01", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_repetition_top_n_grams_ratio_out_of_range() {
	let yaml = base_valid_yaml().replacen("top_n_grams: [[2, 0.2]]", "top_n_grams: [[2, 1.2]]", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_repetition_dup_n_grams_ratio_out_of_range() {
	let yaml = base_valid_yaml().replacen("dup_n_grams: [[3, 0.2]]", "dup_n_grams: [[3, -0.2]]", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

// -------- GopherQualityFilter --------

#[test]
fn test_gopher_quality_symbol_ratio_out_of_range() {
	let yaml = base_valid_yaml().replacen("max_symbol_word_ratio: 0.2", "max_symbol_word_ratio: -0.1", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_quality_bullet_ratio_out_of_range() {
	let yaml = base_valid_yaml().replacen("max_bullet_lines_ratio: 0.2", "max_bullet_lines_ratio: 2.0", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_quality_ellipsis_ratio_out_of_range() {
	let yaml = base_valid_yaml().replacen("max_ellipsis_lines_ratio: 0.2", "max_ellipsis_lines_ratio: -0.5", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_quality_non_alpha_ratio_out_of_range() {
	let yaml = base_valid_yaml().replacen("max_non_alpha_words_ratio: 0.2", "max_non_alpha_words_ratio: 1.5", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_quality_min_doc_words_greater_than_max() {
	let yaml = base_valid_yaml()
		.replacen("min_doc_words: 10", "min_doc_words: 200", 1)
		.replacen("max_doc_words: 100", "max_doc_words: 100", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_quality_min_avg_word_length_greater_than_max() {
	let yaml = base_valid_yaml()
		.replacen("min_avg_word_length: 3.0", "min_avg_word_length: 11.0", 1)
		.replacen("max_avg_word_length: 10.0", "max_avg_word_length: 10.0", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_quality_min_stop_words_must_be_positive_if_provided() {
	let yaml = base_valid_yaml().replacen("min_stop_words: 5", "min_stop_words: 0", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_gopher_quality_stop_words_if_some_must_not_be_empty() {
	let yaml = base_valid_yaml().replacen(r#"stop_words: ["the", "and"]"#, "stop_words: []", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

// -------- C4BadWordsFilter --------

#[test]
fn test_c4badwords_keep_fraction_must_be_ratio() {
	let yaml = base_valid_yaml().replacen("keep_fraction: 0.5", "keep_fraction: 1.5", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_c4badwords_default_language_must_not_be_empty() {
	let yaml = base_valid_yaml().replacen(r#"default_language: "en""#, r#"default_language: "" "#, 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

// -------- LanguageDetectionFilter --------

#[test]
fn test_language_detection_min_confidence_out_of_range() {
	let yaml = base_valid_yaml().replacen("min_confidence: 0.8", "min_confidence: 1.01", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_language_detection_allowed_languages_must_not_be_empty() {
	let yaml = base_valid_yaml().replacen(r#"allowed_languages: ["en", "fr"]"#, "allowed_languages: []", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

// -------- FineWebQualityFilter --------

#[test]
fn test_fineweb_line_punct_thr_out_of_range() {
	let yaml = base_valid_yaml().replacen("line_punct_thr: 0.5", "line_punct_thr: -0.01", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_fineweb_short_line_thr_out_of_range() {
	let yaml = base_valid_yaml().replacen("short_line_thr: 0.5", "short_line_thr: 1.5", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_fineweb_char_duplicates_ratio_out_of_range() {
	let yaml = base_valid_yaml().replacen("char_duplicates_ratio: 0.2", "char_duplicates_ratio: 2.0", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_fineweb_new_line_ratio_out_of_range() {
	let yaml = base_valid_yaml().replacen("new_line_ratio: 0.2", "new_line_ratio: -0.2", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_fineweb_short_line_length_must_be_positive() {
	let yaml = base_valid_yaml().replacen("short_line_length: 5", "short_line_length: 0", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

#[test]
fn test_fineweb_stop_chars_if_some_must_not_be_empty() {
	let yaml = base_valid_yaml().replacen(r#"stop_chars: [";", "."]"#, "stop_chars: []", 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}

// -------- TokenCounter --------

#[test]
fn test_token_counter_tokenizer_name_must_not_be_empty() {
	let yaml = base_valid_yaml().replacen(r#"tokenizer_name: "gpt2""#, r#"tokenizer_name: "" "#, 1);
	let f = write_temp_config(&yaml);
	let result = load_pipeline_config(f.path());
	assert!(result.is_err());
}