use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use tokenizers::Tokenizer;

use crate::data_model::TextDocument;
use crate::error::{PipelineError, Result};
use crate::executor::ProcessingStep;

/// A processing step that counts tokens in a document using a configured tokenizer.
pub struct TokenCounter {
    tokenizer: Arc<Tokenizer>,
}

impl TokenCounter {
    /// Creates a [`TokenCounter`] by loading a tokenizer from the provided path.
    pub fn new<P: AsRef<Path>>(tokenizer_path: P) -> Result<Self> {
        let tokenizer_path = tokenizer_path.as_ref();
        let tokenizer = Tokenizer::from_file(tokenizer_path).map_err(|err| {
            PipelineError::ConfigError(format!(
                "Failed to load tokenizer from '{}': {}",
                tokenizer_path.display(),
                err
            ))
        })?;

        Ok(Self {
            tokenizer: Arc::new(tokenizer),
        })
    }
}

#[async_trait]
impl ProcessingStep for TokenCounter {
    fn name(&self) -> &'static str {
        "TokenCounter"
    }

    async fn process(&self, mut document: TextDocument) -> Result<TextDocument> {
        let encoding = self
            .tokenizer
            .encode(document.content.as_str(), true)
            .map_err(|err| PipelineError::Unexpected(format!("Tokenization failed: {}", err)))?;

        let token_count = encoding.len();
        document
            .metadata
            .insert("token_count".to_string(), token_count.to_string());

        Ok(document)
    }
}
