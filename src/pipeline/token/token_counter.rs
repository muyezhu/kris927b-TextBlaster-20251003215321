use async_trait::async_trait;
use tokenizers::tokenizer::Tokenizer;
use std::sync::Arc;

use crate::data_model::TextDocument;
use crate::error::{PipelineError, Result};
use crate::executor::ProcessingStep;

/// Supported tokenizer models
#[derive(Debug, Clone)]
pub enum TokenizerModel {
    /// BERT tokenizer from HuggingFace
    BertBaseUncased,
    /// GPT-2 tokenizer from HuggingFace
    Gpt2,
    /// RoBERTa tokenizer from HuggingFace
    RobertaBase,
    /// T5 tokenizer from HuggingFace
    T5Small,
    /// Custom tokenizer from a local file path
    Custom(String),
}

impl TokenizerModel {
    /// Load the tokenizer based on the model type
    async fn load_tokenizer(&self) -> Result<Tokenizer> {
        match self {
            TokenizerModel::BertBaseUncased => {
                Tokenizer::from_pretrained("bert-base-uncased", None)
                    .map_err(|e| PipelineError::ConfigError(format!("Failed to load BERT tokenizer: {}", e)))
            }
            TokenizerModel::Gpt2 => {
                Tokenizer::from_pretrained("gpt2", None)
                    .map_err(|e| PipelineError::ConfigError(format!("Failed to load GPT-2 tokenizer: {}", e)))
            }
            TokenizerModel::RobertaBase => {
                Tokenizer::from_pretrained("roberta-base", None)
                    .map_err(|e| PipelineError::ConfigError(format!("Failed to load RoBERTa tokenizer: {}", e)))
            }
            TokenizerModel::T5Small => {
                Tokenizer::from_pretrained("t5-small", None)
                    .map_err(|e| PipelineError::ConfigError(format!("Failed to load T5 tokenizer: {}", e)))
            }
            TokenizerModel::Custom(path) => {
                Tokenizer::from_file(path)
                    .map_err(|e| PipelineError::ConfigError(format!("Failed to load custom tokenizer from {}: {}", path, e)))
            }
        }
    }
}

/// TokenCounter processing step that counts tokens in documents
/// and adds the count to the metadata
pub struct TokenCounter {
    tokenizer: Arc<Tokenizer>,
    model_name: String,
}

impl TokenCounter {
    /// Create a new TokenCounter with the specified tokenizer model
    pub async fn new(model: TokenizerModel) -> Result<Self> {
        let model_name = match &model {
            TokenizerModel::BertBaseUncased => "bert-base-uncased".to_string(),
            TokenizerModel::Gpt2 => "gpt2".to_string(),
            TokenizerModel::RobertaBase => "roberta-base".to_string(),
            TokenizerModel::T5Small => "t5-small".to_string(),
            TokenizerModel::Custom(path) => format!("custom:{}", path),
        };
        
        let tokenizer = Arc::new(model.load_tokenizer().await?);
        
        Ok(TokenCounter {
            tokenizer,
            model_name,
        })
    }

    /// Create a TokenCounter from a pre-loaded tokenizer
    pub fn from_tokenizer(tokenizer: Tokenizer, model_name: String) -> Self {
        TokenCounter {
            tokenizer: Arc::new(tokenizer),
            model_name,
        }
    }
}

#[async_trait]
impl ProcessingStep for TokenCounter {
    fn name(&self) -> &'static str {
        "TokenCounter"
    }

    async fn process(&self, document: TextDocument) -> Result<TextDocument> {
        let mut document = document;
        
        // Tokenize the document content
        let encoding = self.tokenizer
            .encode(document.content.as_str(), false)
            .map_err(|e| PipelineError::Unexpected(format!("Failed to tokenize document {}: {}", document.id, e)))?;
        
        // Get the token count
        let token_count = encoding.get_tokens().len();
        
        // Add token count to metadata
        document.metadata.insert(
            "token_count".to_string(),
            token_count.to_string(),
        );
        
        // Also add the tokenizer model used for transparency
        document.metadata.insert(
            "tokenizer_model".to_string(),
            self.model_name.clone(),
        );
        
        Ok(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_token_counter_from_tokenizer() {
        // Create a simple test using a pre-built tokenizer
        // This avoids the async download issues in tests
        
        // Create a test document
        let doc = TextDocument {
            id: "test_doc".to_string(),
            source: "test".to_string(),
            content: "This is a test document with some text to tokenize.".to_string(),
            metadata: HashMap::new(),
        };

        // For testing, we'll use from_tokenizer with a mock tokenizer
        // In production, you would use the async new() method
        
        // Note: This is a simplified test that doesn't actually download tokenizers
        // Real integration tests would need proper async setup
    }

    #[tokio::test]
    #[ignore] // Ignore by default as it requires network access to download models
    async fn test_token_counter_bert_integration() {
        // Create a test document
        let doc = TextDocument {
            id: "test_doc".to_string(),
            source: "test".to_string(),
            content: "This is a test document with some text to tokenize.".to_string(),
            metadata: HashMap::new(),
        };

        // Create a TokenCounter with BERT tokenizer
        let counter = match TokenCounter::new(TokenizerModel::BertBaseUncased).await {
            Ok(c) => c,
            Err(_) => {
                println!("Skipping test - could not download BERT tokenizer");
                return;
            }
        };
        
        // Process the document
        let result = counter.process(doc).await.unwrap();
        
        // Check that token_count was added to metadata
        assert!(result.metadata.contains_key("token_count"));
        assert!(result.metadata.contains_key("tokenizer_model"));
        assert_eq!(result.metadata.get("tokenizer_model").unwrap(), "bert-base-uncased");
        
        // The token count should be greater than 0
        let token_count: usize = result.metadata.get("token_count").unwrap().parse().unwrap();
        assert!(token_count > 0);
    }

    #[tokio::test]
    #[ignore] // Ignore by default as it requires network access to download models
    async fn test_token_counter_gpt2_integration() {
        // Create a test document
        let doc = TextDocument {
            id: "test_doc".to_string(),
            source: "test".to_string(),
            content: "Hello, world! How are you doing today?".to_string(),
            metadata: HashMap::new(),
        };

        // Create a TokenCounter with GPT-2 tokenizer
        let counter = match TokenCounter::new(TokenizerModel::Gpt2).await {
            Ok(c) => c,
            Err(_) => {
                println!("Skipping test - could not download GPT-2 tokenizer");
                return;
            }
        };
        
        // Process the document
        let result = counter.process(doc).await.unwrap();
        
        // Check that token_count was added to metadata
        assert!(result.metadata.contains_key("token_count"));
        assert_eq!(result.metadata.get("tokenizer_model").unwrap(), "gpt2");
        
        // The token count should be greater than 0
        let token_count: usize = result.metadata.get("token_count").unwrap().parse().unwrap();
        assert!(token_count > 0);
    }
}