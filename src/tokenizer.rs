use crate::vocabulary::Vocabulary;
use crate::normalizer::Normalizer;

#[derive(Debug, Clone)]
struct LatticeNode {
    #[allow(dead_code)]
    piece: String,
    piece_id: usize,
    pos: usize,
    #[allow(dead_code)]
    length: usize,
    score: f64,
    prev: Option<usize>,
}

impl LatticeNode {
    fn new(piece: String, piece_id: usize, pos: usize, length: usize, score: f64) -> Self {
        Self {
            piece,
            piece_id,
            pos,
            length,
            score,
            prev: None,
        }
    }
}

pub struct SentencePieceTokenizer {
    vocabulary: Vocabulary,
    normalizer: Normalizer,
    alpha: f64, // Smoothing parameter for unigram language model
}

impl SentencePieceTokenizer {
    pub fn new(vocabulary: Vocabulary) -> Self {
        Self {
            vocabulary,
            normalizer: Normalizer::new(),
            alpha: 0.0,
        }
    }

    pub fn with_normalizer(vocabulary: Vocabulary, normalizer: Normalizer) -> Self {
        Self {
            vocabulary,
            normalizer,
            alpha: 0.0,
        }
    }

    pub fn with_alpha(mut self, alpha: f64) -> Self {
        self.alpha = alpha;
        self
    }

    pub fn encode(&self, text: &str) -> crate::Result<Vec<usize>> {
        if text.is_empty() {
            return Ok(vec![]);
        }

        let normalized = self.normalizer.normalize(text);
        let tokens = self.encode_unigram(&normalized)?;
        Ok(tokens)
    }

    pub fn encode_as_pieces(&self, text: &str) -> crate::Result<Vec<String>> {
        let token_ids = self.encode(text)?;
        let pieces = token_ids
            .iter()
            .map(|&id| {
                self.vocabulary
                    .id_to_piece(id)
                    .unwrap_or("<unk>")
                    .to_string()
            })
            .collect();
        Ok(pieces)
    }

    pub fn decode(&self, token_ids: &[usize]) -> String {
        let pieces: Vec<String> = token_ids
            .iter()
            .map(|&id| {
                self.vocabulary
                    .id_to_piece(id)
                    .unwrap_or("<unk>")
                    .to_string()
            })
            .collect();
        
        self.normalizer.denormalize(&pieces)
    }

    pub fn decode_pieces(&self, pieces: &[String]) -> String {
        self.normalizer.denormalize(pieces)
    }

    fn encode_unigram(&self, text: &str) -> crate::Result<Vec<usize>> {
        if text.is_empty() {
            return Ok(vec![]);
        }

        let chars: Vec<char> = text.chars().collect();
        let text_len = chars.len();
        
        // Build lattice using Viterbi algorithm
        let mut lattice: Vec<Vec<LatticeNode>> = vec![vec![]; text_len + 1];
        
        // Initialize with BOS (Beginning of Sentence)
        lattice[0].push(LatticeNode::new(
            "<s>".to_string(),
            self.vocabulary.bos_id.unwrap_or(0),
            0,
            0,
            0.0,
        ));

        // Forward pass: build the lattice
        for pos in 0..text_len {
            if lattice[pos].is_empty() {
                continue;
            }

            // Try all possible pieces starting from this position
            for piece_len in 1..=std::cmp::min(text_len - pos, 64) {
                let end_pos = pos + piece_len;
                let piece: String = chars[pos..end_pos].iter().collect();
                
                if let Some(&piece_id) = self.vocabulary.piece_to_id.get(&piece) {
                    let piece_score = self.vocabulary.get_score(piece_id);
                    
                    // Find the best previous node
                    if let Some(best_prev) = lattice[pos].iter().enumerate()
                        .min_by(|(_, a), (_, b)| a.score.partial_cmp(&b.score).unwrap())
                        .map(|(i, _)| i)
                    {
                        let total_score = lattice[pos][best_prev].score + piece_score;
                        
                        let mut node = LatticeNode::new(
                            piece.clone(),
                            piece_id,
                            pos,
                            piece_len,
                            total_score,
                        );
                        node.prev = Some(best_prev);
                        
                        // Add to lattice or replace if better
                        if lattice[end_pos].is_empty() || 
                           total_score < lattice[end_pos][0].score {
                            lattice[end_pos] = vec![node];
                        }
                    }
                }
            }

            // Fallback: add unknown character if no valid piece found
            if pos < text_len && lattice[pos + 1].is_empty() {
                let unk_char = chars[pos].to_string();
                let unk_score = self.vocabulary.get_score(self.vocabulary.unk_id);
                
                if let Some(best_prev) = lattice[pos].iter().enumerate()
                    .min_by(|(_, a), (_, b)| a.score.partial_cmp(&b.score).unwrap())
                    .map(|(i, _)| i)
                {
                    let total_score = lattice[pos][best_prev].score + unk_score;
                    
                    let mut node = LatticeNode::new(
                        unk_char,
                        self.vocabulary.unk_id,
                        pos,
                        1,
                        total_score,
                    );
                    node.prev = Some(best_prev);
                    lattice[pos + 1] = vec![node];
                }
            }
        }

        // Backward pass: trace back to get the best path
        let mut result = Vec::new();
        let mut current_pos = text_len;
        
        while current_pos > 0 {
            if lattice[current_pos].is_empty() {
                return Err(crate::TokenizerError {
                    message: format!("Failed to tokenize at position {}", current_pos),
                });
            }
            
            let node = &lattice[current_pos][0];
            if node.pos > 0 { // Skip BOS token
                result.push(node.piece_id);
            }
            
            current_pos = node.pos;
        }

        result.reverse();
        Ok(result)
    }

    pub fn vocab_size(&self) -> usize {
        self.vocabulary.vocab_size()
    }

    pub fn piece_to_id(&self, piece: &str) -> usize {
        self.vocabulary.piece_to_id(piece)
    }

    pub fn id_to_piece(&self, id: usize) -> Option<&str> {
        self.vocabulary.id_to_piece(id)
    }

    pub fn get_unk_id(&self) -> usize {
        self.vocabulary.unk_id
    }

    pub fn normalize_text(&self, text: &str) -> String {
        self.normalizer.normalize(text)
    }

    pub fn get_vocabulary(&self) -> &Vocabulary {
        &self.vocabulary
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vocabulary::{SentencePiece, PieceType};

    fn create_test_tokenizer() -> SentencePieceTokenizer {
        let pieces = vec![
            SentencePiece::new("<unk>".to_string(), -10.0, PieceType::Unknown),
            SentencePiece::new("<s>".to_string(), 0.0, PieceType::Control),
            SentencePiece::new("</s>".to_string(), 0.0, PieceType::Control),
            SentencePiece::new("▁hello".to_string(), -1.5, PieceType::Normal),
            SentencePiece::new("▁world".to_string(), -2.0, PieceType::Normal),
            SentencePiece::new("▁".to_string(), -0.5, PieceType::Normal),
            SentencePiece::new("he".to_string(), -3.0, PieceType::Normal),
            SentencePiece::new("llo".to_string(), -3.5, PieceType::Normal),
            SentencePiece::new("wor".to_string(), -4.0, PieceType::Normal),
            SentencePiece::new("ld".to_string(), -4.5, PieceType::Normal),
        ];

        let vocab = Vocabulary::new(pieces).unwrap();
        SentencePieceTokenizer::new(vocab)
    }

    #[test]
    fn test_encode_decode() {
        let tokenizer = create_test_tokenizer();
        let text = "hello world";
        
        let encoded = tokenizer.encode(text).unwrap();
        assert!(!encoded.is_empty());
        
        let decoded = tokenizer.decode(&encoded);
        assert_eq!(decoded.trim(), text);
    }

    #[test]
    fn test_encode_as_pieces() {
        let tokenizer = create_test_tokenizer();
        let text = "hello";
        
        let pieces = tokenizer.encode_as_pieces(text).unwrap();
        assert!(!pieces.is_empty());
        
        let decoded = tokenizer.decode_pieces(&pieces);
        assert_eq!(decoded.trim(), text);
    }
}
