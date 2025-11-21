use async_trait::async_trait;
use std::sync::Arc;
use tokenizers::Tokenizer;

use crate::data_model::TextDocument;
use crate::error::{PipelineError, Result};
use crate::executor::ProcessingStep;

pub struct TokenCounter {
    tokenizer: Arc<Tokenizer>,
    identifier: String,
}

impl TokenCounter {
    pub fn new(identifier: String) -> Result<Self> {
        let tokenizer = Tokenizer::from_pretrained(&identifier, None).map_err(|e| {
            PipelineError::ConfigError(format!(
                "Failed to load tokenizer '{}': {}",
                identifier, e
            ))
        })?;

        Ok(TokenCounter {
            tokenizer: Arc::new(tokenizer),
            identifier,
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
            .encode(document.content.as_str(), false)
            .map_err(|e| {
                PipelineError::StepError {
                    step_name: self.name().to_string(),
                    source: Box::new(PipelineError::Unexpected(format!(
                        "Tokenization failed for doc {}: {}",
                        document.id, e
                    ))),
                }
            })?;

        let token_count = encoding.get_tokens().len();
        document
            .metadata
            .insert("token_count".to_string(), token_count.to_string());
        document
            .metadata
            .insert("tokenizer".to_string(), self.identifier.clone());

        Ok(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_model::TextDocument;
    use std::collections::HashMap;

    #[tokio::test]
    #[ignore]
    async fn test_token_counter_bert() {
        let document = TextDocument {
            id: "doc1".to_string(),
            source: "test_source".to_string(),
            content: "Hello, world!".to_string(),
            metadata: HashMap::new(),
        };
        let token_counter = TokenCounter::new("bert-base-uncased".to_string()).unwrap();
        let result = token_counter.process(document).await;

        assert!(result.is_ok());
        let processed_document = result.unwrap();
        assert_eq!(
            processed_document.metadata.get("token_count"),
            Some(&"4".to_string())
        );
        assert_eq!(
            processed_document.metadata.get("tokenizer"),
            Some(&"bert-base-uncased".to_string())
        );
    }
}