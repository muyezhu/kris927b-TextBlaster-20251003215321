# TokenCounter Processing Step

The `TokenCounter` is a processing step that tokenizes text documents and adds token count metadata.

## Features

- **Multiple Tokenizer Support**: Supports various pre-trained tokenizers from HuggingFace:
  - BERT (bert-base-uncased)
  - GPT-2
  - RoBERTa (roberta-base)
  - T5 (t5-small)
  - Custom tokenizers from file

- **Metadata Enrichment**: Automatically adds two metadata fields to processed documents:
  - `token_count`: The number of tokens in the document
  - `tokenizer_model`: The model used for tokenization

## Usage

```rust
use TextBlaster::pipeline::token::{TokenCounter, TokenizerModel};
use TextBlaster::data_model::TextDocument;
use TextBlaster::executor::ProcessingStep;

// Create a TokenCounter with GPT-2 tokenizer
let token_counter = TokenCounter::new(TokenizerModel::Gpt2).await?;

// Process a document
let document = TextDocument {
    id: "doc1".to_string(),
    source: "example".to_string(),
    content: "Your text content here".to_string(),
    metadata: HashMap::new(),
};

let result = token_counter.process(document).await?;

// Access the token count
let token_count = result.metadata.get("token_count").unwrap();
```

## Integration with Pipeline

The `TokenCounter` implements the `ProcessingStep` trait and can be seamlessly integrated into a pipeline:

```rust
use TextBlaster::executor::PipelineExecutor;

let steps: Vec<Box<dyn ProcessingStep>> = vec![
    // Other processing steps...
    Box::new(TokenCounter::new(TokenizerModel::BertBaseUncased).await?),
    // More processing steps...
];

let pipeline = PipelineExecutor::new(steps);
```

## Tokenizer Models

### Pre-trained Models

- `TokenizerModel::BertBaseUncased` - BERT tokenizer, good for general English text
- `TokenizerModel::Gpt2` - GPT-2 tokenizer, optimized for generative tasks
- `TokenizerModel::RobertaBase` - RoBERTa tokenizer, robust BERT variant
- `TokenizerModel::T5Small` - T5 tokenizer, good for text-to-text tasks

### Custom Tokenizers

You can load custom tokenizers from file:

```rust
let custom_tokenizer = TokenCounter::new(
    TokenizerModel::Custom("/path/to/tokenizer.json".to_string())
).await?;
```

## Performance Considerations

- Tokenizers are loaded once and cached using `Arc` for efficient sharing
- The tokenization process is CPU-bound, so consider parallelization for large batches
- Model downloads happen on first use and are cached locally

## Error Handling

The TokenCounter returns appropriate `PipelineError` variants:
- `ConfigError`: When tokenizer loading fails
- `Unexpected`: When tokenization of a specific document fails

## Testing

Run integration tests (requires network access for model downloads):

```bash
cargo test --lib token_counter -- --ignored
```