pub mod tokenizer;
pub mod vocabulary;
pub mod normalizer;

pub use tokenizer::SentencePieceTokenizer;
pub use vocabulary::{Vocabulary, SentencePiece, PieceType};
pub use normalizer::Normalizer;

#[derive(Debug, Clone)]
pub struct TokenizerError {
    pub message: String,
}

impl std::fmt::Display for TokenizerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TokenizerError: {}", self.message)
    }
}

impl std::error::Error for TokenizerError {}

pub type Result<T> = std::result::Result<T, TokenizerError>;
