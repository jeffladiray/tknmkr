use rs_token::{SentencePieceTokenizer, Vocabulary, SentencePiece, PieceType};
use parquet::file::reader::{FileReader, SerializedFileReader};
use std::fs::{File, read_dir, read_to_string};
use std::env;
use std::collections::HashMap;

fn load_vocabulary_from_data_folder() -> Result<Vocabulary, Box<dyn std::error::Error>> {
    let data_dir = "data";
    println!("🔍 Scanning directory: {}", data_dir);
    
    let mut all_text = String::new();
    let mut file_count = 0;
    
    // Read all .txt files from the data directory
    let entries = read_dir(data_dir)?;
    let mut total_files = 0;
    
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("txt") {
            total_files += 1;
            if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                if file_name.starts_with("error_") {
                    continue; // Skip error log files
                }
                
                match read_to_string(&path) {
                    Ok(content) => {
                        all_text.push_str(&content);
                        all_text.push(' '); // Add space between files
                        file_count += 1;
                        
                        if file_count <= 5 {
                            println!("   📄 Loaded: {}", file_name);
                        } else if file_count == 6 {
                            println!("   📄 ... and {} more files", total_files - 5);
                        }
                    }
                    Err(e) => {
                        println!("   ⚠️  Could not read {}: {}", file_name, e);
                    }
                }
            }
        }
    }
    
    println!("✅ Loaded {} text files from data/ folder", file_count);
    println!("📊 Total text length: {} characters", all_text.len());
    
    // Create vocabulary from the text content
    create_vocabulary_from_text(&all_text)
}

fn load_vocabulary_from_text_file(file_path: &str) -> Result<Vocabulary, Box<dyn std::error::Error>> {
    println!("🔍 Reading text file: {}", file_path);
    
    let content = read_to_string(file_path)?;
    println!("📊 File size: {} characters", content.len());
    
    if content.len() > 1000 {
        println!("📄 Content preview: {}...", &content[..200]);
    } else {
        println!("📄 Content preview: {}", &content[..content.len().min(200)]);
    }
    
    create_vocabulary_from_text(&content)
}

fn create_vocabulary_from_text(text: &str) -> Result<Vocabulary, Box<dyn std::error::Error>> {
    println!("🔤 Analyzing text to create vocabulary...");
    
    // Simple tokenization approach - split on whitespace and punctuation
    let words: Vec<&str> = text
        .split_whitespace()
        .collect();
    
    // Count word frequencies
    let mut word_counts = HashMap::new();
    for word in words {
        // Clean word (remove punctuation, convert to lowercase)
        let cleaned_word = word
            .chars()
            .filter(|c| c.is_alphabetic() || c.is_numeric())
            .collect::<String>()
            .to_lowercase();
        
        if !cleaned_word.is_empty() && cleaned_word.len() > 1 {
            *word_counts.entry(cleaned_word).or_insert(0) += 1;
        }
    }
    
    println!("📈 Found {} unique words", word_counts.len());
    
    // Convert to SentencePiece format and create vocabulary
    let mut pieces = Vec::new();
    
    // Add special tokens
    pieces.push(SentencePiece::new("<unk>".to_string(), -10.0, PieceType::Unknown));
    pieces.push(SentencePiece::new("<s>".to_string(), 0.0, PieceType::Control));
    pieces.push(SentencePiece::new("</s>".to_string(), 0.0, PieceType::Control));
    
    // Add most frequent words as pieces with SentencePiece prefix
    let mut sorted_words: Vec<_> = word_counts.iter().collect();
    sorted_words.sort_by(|a, b| b.1.cmp(a.1)); // Sort by count descending
    
    // Take top words and convert to SentencePiece format
    for (word, count) in sorted_words.iter().take(500) { // Limit to top 500 words
        // Calculate score based on frequency (more frequent = higher score)
        let score = -(**count as f64).ln(); // Negative log of count
        let piece_text = format!("▁{}", word); // Add SentencePiece prefix
        pieces.push(SentencePiece::new(piece_text, score, PieceType::Normal));
    }
    
    println!("✅ Created vocabulary with {} pieces (including special tokens)", pieces.len());
    println!("🔝 Top 10 most frequent words:");
    for (i, (word, count)) in sorted_words.iter().take(10).enumerate() {
        println!("   {}. '{}' ({} occurrences)", i + 1, word, count);
    }
    
    Ok(Vocabulary::new(pieces)?)
}

fn load_vocabulary_from_parquet(parquet_path: &str) -> Result<Vocabulary, Box<dyn std::error::Error>> {
    println!("🔍 Reading parquet file: {}", parquet_path);
    
    let file = File::open(parquet_path)?;
    let reader = SerializedFileReader::new(file)?;
    
    println!("📊 Parquet file metadata:");
    let metadata = reader.metadata();
    let schema = metadata.file_metadata().schema_descr();
    println!("   - Schema columns: {}", schema.num_columns());
    println!("   - Number of row groups: {}", metadata.num_row_groups());
    println!("   - Total rows: {}", metadata.file_metadata().num_rows());
    
    // Print column information
    println!("   - Columns:");
    for i in 0..schema.num_columns() {
        let col_desc = schema.column(i);
        println!("     {}. {} ({})", i, col_desc.name(), col_desc.physical_type());
    }
    
    // For now, we'll create a demo vocabulary since full parquet parsing is complex
    // In a real implementation, you would:
    // 1. Use arrow-rs integration for easier parquet reading
    // 2. Convert arrow RecordBatch to your vocabulary format
    // 3. Handle different column types and schemas appropriately
    
    let mut pieces = Vec::new();
    
    // Add special tokens
    pieces.push(SentencePiece::new("<unk>".to_string(), -10.0, PieceType::Unknown));
    pieces.push(SentencePiece::new("<s>".to_string(), 0.0, PieceType::Control));
    pieces.push(SentencePiece::new("</s>".to_string(), 0.0, PieceType::Control));
    
    // Add some example tokens (in a real implementation, these would come from the parquet file)
    pieces.push(SentencePiece::new("▁The".to_string(), -1.2, PieceType::Normal));
    pieces.push(SentencePiece::new("▁and".to_string(), -1.0, PieceType::Normal));
    pieces.push(SentencePiece::new("▁of".to_string(), -1.1, PieceType::Normal));
    pieces.push(SentencePiece::new("▁to".to_string(), -0.9, PieceType::Normal));
    pieces.push(SentencePiece::new("▁in".to_string(), -1.3, PieceType::Normal));
    pieces.push(SentencePiece::new("▁for".to_string(), -1.4, PieceType::Normal));
    pieces.push(SentencePiece::new("▁with".to_string(), -1.6, PieceType::Normal));
    pieces.push(SentencePiece::new("▁from".to_string(), -1.7, PieceType::Normal));
    pieces.push(SentencePiece::new("▁data".to_string(), -2.0, PieceType::Normal));
    pieces.push(SentencePiece::new("▁parquet".to_string(), -3.0, PieceType::Normal));
    pieces.push(SentencePiece::new("▁file".to_string(), -2.2, PieceType::Normal));
    pieces.push(SentencePiece::new("▁loaded".to_string(), -2.8, PieceType::Normal));
    pieces.push(SentencePiece::new("▁vocabulary".to_string(), -3.2, PieceType::Normal));
    pieces.push(SentencePiece::new("▁tokenizer".to_string(), -3.5, PieceType::Normal));
    
    println!("✅ Parsed parquet structure and created {} vocabulary entries", pieces.len());
    println!("   ⚠️  Note: This is a demo implementation showing parquet file introspection");
    println!("   💡 For production use, implement full parquet data parsing");
    
    Ok(Vocabulary::new(pieces)?)
}



fn create_demo_vocabulary() -> Result<Vocabulary, Box<dyn std::error::Error>> {
    let pieces = vec![
        // Special tokens
        SentencePiece::new("<unk>".to_string(), -10.0, PieceType::Unknown),
        SentencePiece::new("<s>".to_string(), 0.0, PieceType::Control),
        SentencePiece::new("</s>".to_string(), 0.0, PieceType::Control),
        
        // Common subwords with SentencePiece prefix (▁ represents space)
        SentencePiece::new("▁Hello".to_string(), -1.5, PieceType::Normal),
        SentencePiece::new("▁world".to_string(), -2.0, PieceType::Normal),
        SentencePiece::new("▁this".to_string(), -1.8, PieceType::Normal),
        SentencePiece::new("▁is".to_string(), -1.2, PieceType::Normal),
        SentencePiece::new("▁a".to_string(), -0.8, PieceType::Normal),
        SentencePiece::new("▁test".to_string(), -2.2, PieceType::Normal),
        SentencePiece::new("▁token".to_string(), -2.5, PieceType::Normal),
        SentencePiece::new("izer".to_string(), -3.0, PieceType::Normal),
        SentencePiece::new("▁example".to_string(), -2.8, PieceType::Normal),
        
        // Some character-level fallbacks
        SentencePiece::new("▁".to_string(), -0.5, PieceType::Normal),
        SentencePiece::new("ing".to_string(), -3.2, PieceType::Normal),
        SentencePiece::new("ed".to_string(), -3.5, PieceType::Normal),
        SentencePiece::new("er".to_string(), -3.8, PieceType::Normal),
    ];
    
    Ok(Vocabulary::new(pieces)?)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚂 SentencePiece Unigram Tokenizer Demo");
    println!("=====================================\n");

    // Check command line arguments
    let args: Vec<String> = env::args().collect();
    let vocab = if args.len() > 1 {
        let file_path = &args[1];
        
        if file_path.ends_with(".parquet") {
            println!("📁 Loading vocabulary from parquet file: {}", file_path);
            load_vocabulary_from_parquet(file_path)?
        } else if file_path.ends_with(".txt") {
            println!("� Loading vocabulary from text file: {}", file_path);
            load_vocabulary_from_text_file(file_path)?
        } else {
            println!("❌ Unsupported file format. Use .txt or .parquet files");
            return Err("Unsupported file format".into());
        }
    } else {
        println!("📂 Loading vocabulary from all text files in data/ folder");
        println!("   💡 Available options:");
        println!("      cargo run                    - Load from data/ folder");
        println!("      cargo run -- <file.txt>     - Load from specific text file");
        println!("      cargo run -- <file.parquet> - Load from parquet file");
        load_vocabulary_from_data_folder()?
    };

    // Create tokenizer
    let tokenizer = SentencePieceTokenizer::new(vocab);

    println!("📚 Vocabulary Information:");
    println!("  - Vocab size: {}", tokenizer.vocab_size());
    println!("  - UNK token ID: {}", tokenizer.get_unk_id());
    println!();

    // Demonstrate idx -> token mapping
    println!("🔢 Token ID -> Token mappings:");
    for i in 0..tokenizer.vocab_size() {
        if let Some(piece) = tokenizer.id_to_piece(i) {
            println!("  ID {:2} -> '{}'", i, piece);
        }
    }
    println!();

    // Demonstrate token -> idx mapping
    println!("🔤 Token -> ID mappings:");
    let test_tokens = ["<unk>", "<s>", "</s>", "▁Hello", "▁world", "▁test", "izer", "nonexistent"];
    for token in &test_tokens {
        let id = tokenizer.piece_to_id(token);
        println!("  '{}' -> ID {}", token, id);
    }
    println!();

    // Demonstrate manual token ID to piece conversion
    println!("🔄 Manual Token ID to Piece Conversions:");
    let sample_ids = vec![3, 4, 8, 10, 0, 1, 2];
    for &id in &sample_ids {
        if let Some(piece) = tokenizer.id_to_piece(id) {
            println!("  decode_id({}) -> '{}'", id, piece);
        } else {
            println!("  decode_id({}) -> [INVALID ID]", id);
        }
    }
    println!();

    // Demonstrate manual piece to token ID conversion
    println!("🔄 Manual Piece to Token ID Conversions:");
    let sample_pieces = vec!["▁Hello", "▁world", "▁test", "izer", "<unk>", "<s>", "</s>", "invalid_piece"];
    for piece in &sample_pieces {
        let id = tokenizer.piece_to_id(piece);
        println!("  encode_piece('{}') -> {}", piece, id);
    }
    println!();

    // Demonstrate batch conversions
    println!("📦 Batch Conversions:");
    
    // Convert a sequence of IDs to tokens
    let id_sequence = vec![3, 4, 6, 7, 8]; // "▁Hello ▁world ▁is ▁a ▁test"
    let decoded_tokens: Vec<String> = id_sequence.iter()
        .map(|&id| tokenizer.id_to_piece(id).unwrap_or("<INVALID>").to_string())
        .collect();
    println!("  IDs {} -> Tokens {:?}", format!("{:?}", id_sequence), decoded_tokens);
    
    // Convert tokens back to IDs
    let encoded_ids: Vec<usize> = decoded_tokens.iter()
        .map(|token| tokenizer.piece_to_id(token))
        .collect();
    println!("  Tokens {:?} -> IDs {:?}", decoded_tokens, encoded_ids);
    
    // Verify round-trip
    if id_sequence == encoded_ids {
        println!("  ✅ Batch round-trip successful!");
    } else {
        println!("  ⚠️  Batch round-trip failed!");
    }

    println!("\n🎉 SPU Tokenizer Demo Complete!");
    println!("   - idx -> token: Use tokenizer.id_to_piece(id)");
    println!("   - token -> idx: Use tokenizer.piece_to_id(piece)");
    Ok(())
}
