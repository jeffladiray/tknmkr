# SentencePiece Unigram Tokenizer in Rust

A Rust implementation of a SentencePiece unigram tokenizer, featuring the Viterbi algorithm for optimal segmentation and proper text normalization.

## Features

- **Unigram Language Model**: Uses probabilistic scoring to find optimal tokenization
- **Viterbi Algorithm**: Implements dynamic programming for efficient optimal path finding
- **Text Normalization**: Handles Unicode normalization, whitespace processing, and meta-symbol handling
- **SentencePiece Compatible**: Follows SentencePiece conventions with `▁` prefix for word boundaries
- **Comprehensive Vocabulary Support**: Handles special tokens (UNK, BOS, EOS, PAD) and different piece types

## Architecture

### Core Components

1. **Vocabulary** (`src/vocabulary.rs`)
   - Manages sentence pieces with associated scores
   - Supports different piece types (Normal, Unknown, Control, etc.)
   - Provides efficient piece-to-ID and ID-to-piece mapping

2. **Tokenizer** (`src/tokenizer.rs`)
   - Implements the unigram language model
   - Uses Viterbi algorithm for optimal tokenization
   - Handles encoding text to token IDs and decoding back to text

3. **Normalizer** (`src/normalizer.rs`)
   - Performs text preprocessing (Unicode normalization, whitespace handling)
   - Adds SentencePiece meta-symbols (`▁` for word boundaries)
   - Handles denormalization for decoding

### Algorithm Details

The tokenizer uses a **unigram language model** with the **Viterbi algorithm**:

1. **Lattice Construction**: Build a directed acyclic graph where nodes represent positions in the text
2. **Forward Pass**: For each position, find all possible pieces and compute cumulative scores
3. **Optimal Path**: Use dynamic programming to find the path with the highest probability (lowest negative log-likelihood)
4. **Backtracking**: Trace back from the end to reconstruct the optimal tokenization

The scoring function uses:
```
score(piece) = log(P(piece))
total_score = Σ score(piece_i)
```

## Usage

### Basic Example

```rust
use rs_token::{SentencePieceTokenizer, Vocabulary, SentencePiece, PieceType};

// Create vocabulary
let pieces = vec![
    SentencePiece::new("<unk>".to_string(), -10.0, PieceType::Unknown),
    SentencePiece::new("▁hello".to_string(), -1.0, PieceType::Normal),
    SentencePiece::new("▁world".to_string(), -1.2, PieceType::Normal),
    // ... more pieces
];

let vocab = Vocabulary::new(pieces)?;
let tokenizer = SentencePieceTokenizer::new(vocab);

// Tokenize text
let text = "hello world";
let token_ids = tokenizer.encode(text)?;
let pieces = tokenizer.encode_as_pieces(text)?;

// Decode back to text
let decoded = tokenizer.decode(&token_ids);
```

### Running the Demo

```bash
# Run the comprehensive demo
cargo run

# Run unit tests
cargo test

# Build the project
cargo build --release
```

## Project Structure

```
rs-token/
├── Cargo.toml              # Dependencies and project configuration
├── src/
│   ├── lib.rs              # Main library interface
│   ├── main.rs             # Demo application
│   ├── vocabulary.rs       # Vocabulary and sentence piece structures
│   ├── tokenizer.rs        # Core tokenizer with unigram language model
│   └── normalizer.rs       # Text normalization and preprocessing
└── README.md               # This file
```

## Dependencies

- `serde`: Serialization support for vocabulary
- `regex`: Pattern matching for text normalization
- `unicode-normalization`: Unicode NFC normalization
- `log`: Logging support

## Implementation Notes

### Unigram Language Model

The unigram model assumes that the probability of a tokenization is the product of the probabilities of its constituent pieces:

```
P(tokenization) = ∏ P(piece_i)
```

This is converted to log-space for numerical stability:

```
log P(tokenization) = Σ log P(piece_i)
```

### Viterbi Algorithm

The Viterbi algorithm finds the most likely tokenization by:

1. **Initialization**: Start with BOS (beginning of sentence) token
2. **Recursion**: For each position, consider all possible pieces and select the path with highest score
3. **Termination**: Select the best path reaching the end of the text
4. **Backtracking**: Reconstruct the optimal tokenization

### Text Normalization

Following SentencePiece conventions:

- **Unicode Normalization**: Convert to NFC form
- **Whitespace Handling**: Normalize multiple spaces to single space
- **Meta Symbols**: Use `▁` to represent word boundaries
- **Dummy Prefix**: Add `▁` at the beginning of text

## Performance Characteristics

- **Time Complexity**: O(n²) where n is the length of input text
- **Space Complexity**: O(n × V) where V is vocabulary size
- **Optimizations**: Early pruning of unlikely paths, efficient lattice representation

## Testing

The implementation includes comprehensive tests covering:

- Vocabulary creation and lookup
- Text normalization and denormalization
- Encoding and decoding round-trips
- Edge cases and error handling

Run tests with:
```bash
cargo test
```

## Future Enhancements

- **Model Loading**: Support for loading SentencePiece models from `.model` files
- **Training**: Implement vocabulary training from corpus
- **Performance**: Optimize lattice construction and Viterbi search
- **Compatibility**: Full compatibility with Google's SentencePiece library

## License

This project is open source and available under standard licensing terms.
