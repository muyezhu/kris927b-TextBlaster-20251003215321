use TextBlaster::data_model::TextDocument;
use TextBlaster::executor::{PipelineExecutor, ProcessingStep};
use TextBlaster::pipeline::token::{TokenCounter, TokenizerModel};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a sample document
    let document = TextDocument {
        id: "example_doc".to_string(),
        source: "example".to_string(),
        content: "This is a sample document to demonstrate token counting. It contains multiple sentences and will be tokenized to count the total number of tokens.".to_string(),
        metadata: HashMap::new(),
    };

    println!("Original document:");
    println!("ID: {}", document.id);
    println!("Content: {}", document.content);
    println!();

    // Create a TokenCounter with GPT-2 tokenizer
    println!("Creating TokenCounter with GPT-2 tokenizer...");
    let token_counter = TokenCounter::new(TokenizerModel::Gpt2).await?;
    
    // Create a pipeline with just the token counter
    let steps: Vec<Box<dyn ProcessingStep>> = vec![
        Box::new(token_counter),
    ];
    
    let pipeline = PipelineExecutor::new(steps);
    
    // Process the document
    println!("Processing document through pipeline...");
    let result = pipeline.run_single_async(document).await?;
    
    // Display results
    println!("\nProcessed document:");
    println!("ID: {}", result.id);
    println!("Content: {}", result.content);
    println!("\nMetadata:");
    for (key, value) in &result.metadata {
        println!("  {}: {}", key, value);
    }
    
    // Try with different tokenizers
    println!("\n--- Testing different tokenizers ---");
    
    let tokenizers = vec![
        ("BERT", TokenizerModel::BertBaseUncased),
        ("RoBERTa", TokenizerModel::RobertaBase),
        ("T5", TokenizerModel::T5Small),
    ];
    
    for (name, model) in tokenizers {
        println!("\n{} tokenizer:", name);
        let test_doc = TextDocument {
            id: format!("test_{}", name.to_lowercase()),
            source: "example".to_string(),
            content: "The quick brown fox jumps over the lazy dog.".to_string(),
            metadata: HashMap::new(),
        };
        
        let counter = TokenCounter::new(model).await?;
        let result = counter.process(test_doc).await?;
        
        println!("  Token count: {}", result.metadata.get("token_count").unwrap());
        println!("  Tokenizer model: {}", result.metadata.get("tokenizer_model").unwrap());
    }
    
    Ok(())
}