# Configuration Validation

TextBlaster's worker binary includes comprehensive configuration validation to catch errors before processing begins.

## Features

### 1. **Command-Line Flag**
Use the `--validate-config` flag to validate a configuration file without starting the worker:

```bash
./worker --validate-config -c config/pipeline_config.yaml
```

Exit codes:
- 0: Configuration is valid (may have warnings)
- 1: Configuration has errors

### 2. **Automatic Startup Validation**
The worker automatically validates the configuration on startup. If there are errors, the worker will not start.

## Validation Checks

### Schema Validation
Each filter type has specific parameter validation:

- **Type checking**: Ensures parameters have correct types
- **Range validation**: Validates numeric parameters are within acceptable ranges
- **Required fields**: Ensures all required parameters are present
- **Empty value checks**: Warns about empty lists or strings

### Logical Validation
The validator also checks for logical issues across the pipeline:

- **Duplicate steps**: Warns if the same filter appears multiple times
- **Step ordering**: Suggests optimal ordering (e.g., language detection before language-dependent filters)
- **TokenCounter position**: Recommends placing TokenCounter as the last step

## Validation Severity Levels

### Error (Γ¥î)
Fatal issues that prevent pipeline execution:
- Invalid parameter values (e.g., fractions > 1.0)
- Missing required fields
- Type mismatches

### Warning (ΓÜá∩╕Å)
Non-fatal issues that might cause unexpected behavior:
- Suboptimal configuration values
- Duplicate filter steps
- Empty pipeline

### Info (Γä╣∩╕Å)
Informational messages for optimization:
- Unknown tokenizer names
- Step ordering suggestions

## Example Output

```
Configuration Validation Results:
==================================================

Γ£ù 14 Error(s) found:
  ERROR: max_word_length (3) is too small, many valid words will be filtered [Step 0: C4QualityFilter]
  ERROR: dup_line_frac must be between 0.0 and 1.0, got 1.5 [Step 1: GopherRepetitionFilter]
  ...

ΓÜá 3 Warning(s) found:
  WARN: min_num_sentences is 0, this will not filter any documents [Step 0: C4QualityFilter]
  WARN: stop_words list is empty, consider removing the parameter to use defaults [Step 2: GopherQualityFilter]
  ...

Γä╣ 1 Info message(s) found:
  INFO: TokenCounter at index 5 is not the last step. Token counts might not reflect final document state. [Step 5: TokenCounter]

==================================================
Γ£ù Validation failed due to errors
```

## Integration with CI/CD

The validation feature can be integrated into CI/CD pipelines:

```yaml
# Example GitHub Actions workflow
- name: Validate Configuration
  run: |
    cargo run --bin worker -- --validate-config -c config/pipeline_config.yaml
```

## Common Validation Errors

1. **Fraction out of range**: Parameters expecting percentages must be between 0.0 and 1.0
2. **Min > Max**: Minimum values cannot exceed maximum values
3. **Empty required lists**: Lists like `allowed_languages` cannot be empty
4. **Invalid n-gram size**: N-gram sizes must be positive integers

## Best Practices

1. Always validate configuration changes before deployment
2. Pay attention to warnings - they often indicate suboptimal settings
3. Use the validation in CI/CD to catch configuration errors early
4. Keep configurations in version control to track changes