use async_trait::async_trait;
use tokenizers::Tokenizer;

use crate::data_model::TextDocument;
use crate::error::Result;
use crate::executor::ProcessingStep;

pub struct TokenCounter {
    tokenizer: Tokenizer,
}

impl TokenCounter {
    pub fn new(identifier: &str) -> Result<Self> {
        let tokenizer = Tokenizer::from_pretrained(identifier, None)
            .map_err(|e| crate::error::PipelineError::ConfigError(e.to_string()))?;
        Ok(TokenCounter { tokenizer })
    }
}

#[async_trait]
impl ProcessingStep for TokenCounter {
    fn name(&self) -> &'static str {
        "TokenCounter"
    }

    async fn process(&self, document: TextDocument) -> Result<TextDocument> {
        let mut document = document;
        let encoding = self.tokenizer.encode(document.content.as_str(), false)
            .map_err(|e| crate::error::PipelineError::StepError {
                source: Box::new(crate::error::PipelineError::Unexpected(e.to_string())),
                step_name: self.name().to_string(),
            })?;
        
        let token_count = encoding.len();
        document.metadata.insert("token_count".to_string(), token_count.to_string());

        Ok(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_model::TextDocument;
    use std::collections::HashMap;

    fn create_test_doc(id: &str, content: &str) -> TextDocument {
        TextDocument {
            id: id.to_string(),
            source: "test_source".to_string(),
            content: content.to_string(),
            metadata: HashMap::new(),
        }
    }

    #[tokio::test]
    async fn test_token_counter() {
        let document = create_test_doc("doc1", "Hello, world!");
        let token_counter = TokenCounter::new("bert-base-uncased").unwrap();
        let result = token_counter.process(document).await;

        assert!(result.is_ok());
        let processed_document = result.unwrap();
        assert_eq!(processed_document.metadata.get("token_count"), Some(&"4".to_string()));
    }
}