use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PieceType {
    Normal = 1,
    Unknown = 2,
    Control = 3,
    UserDefined = 4,
    Unused = 5,
    Byte = 6,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentencePiece {
    pub piece: String,
    pub score: f64,
    pub piece_type: PieceType,
}

impl SentencePiece {
    pub fn new(piece: String, score: f64, piece_type: PieceType) -> Self {
        Self {
            piece,
            score,
            piece_type,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Vocabulary {
    pub pieces: Vec<SentencePiece>,
    pub piece_to_id: HashMap<String, usize>,
    pub unk_id: usize,
    pub bos_id: Option<usize>,
    pub eos_id: Option<usize>,
    pub pad_id: Option<usize>,
}

impl Vocabulary {
    pub fn new(pieces: Vec<SentencePiece>) -> crate::Result<Self> {
        let mut piece_to_id = HashMap::new();
        let mut unk_id = None;
        let mut bos_id = None;
        let mut eos_id = None;
        let mut pad_id = None;

        for (id, piece) in pieces.iter().enumerate() {
            piece_to_id.insert(piece.piece.clone(), id);
            
            match piece.piece.as_str() {
                "<unk>" => unk_id = Some(id),
                "<s>" => bos_id = Some(id),
                "</s>" => eos_id = Some(id),
                "<pad>" => pad_id = Some(id),
                _ => {}
            }
        }

        let unk_id = unk_id.ok_or_else(|| crate::TokenizerError {
            message: "Unknown token <unk> not found in vocabulary".to_string(),
        })?;

        Ok(Self {
            pieces,
            piece_to_id,
            unk_id,
            bos_id,
            eos_id,
            pad_id,
        })
    }

    pub fn piece_to_id(&self, piece: &str) -> usize {
        self.piece_to_id.get(piece).copied().unwrap_or(self.unk_id)
    }

    pub fn id_to_piece(&self, id: usize) -> Option<&str> {
        self.pieces.get(id).map(|p| p.piece.as_str())
    }

    pub fn get_score(&self, id: usize) -> f64 {
        self.pieces.get(id).map(|p| p.score).unwrap_or(f64::NEG_INFINITY)
    }

    pub fn vocab_size(&self) -> usize {
        self.pieces.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vocabulary_creation() {
        let pieces = vec![
            SentencePiece::new("<unk>".to_string(), 0.0, PieceType::Unknown),
            SentencePiece::new("<s>".to_string(), 0.0, PieceType::Control),
            SentencePiece::new("</s>".to_string(), 0.0, PieceType::Control),
            SentencePiece::new("hello".to_string(), -1.5, PieceType::Normal),
        ];

        let vocab = Vocabulary::new(pieces).unwrap();
        assert_eq!(vocab.unk_id, 0);
        assert_eq!(vocab.bos_id, Some(1));
        assert_eq!(vocab.eos_id, Some(2));
        assert_eq!(vocab.piece_to_id("hello"), 3);
        assert_eq!(vocab.piece_to_id("nonexistent"), 0); // Should return unk_id
    }
}
