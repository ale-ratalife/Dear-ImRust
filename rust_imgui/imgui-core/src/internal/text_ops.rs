//! Text operations

/// Find word boundaries
pub fn find_word_boundaries(text: &str, start: usize, end: usize) -> (usize, usize) {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();

    let mut word_start = start.min(len);
    let mut word_end = end.min(len);

    // Move start back to word boundary
    while word_start > 0 {
        let c = chars[word_start - 1];
        if c.is_whitespace() || c.is_ascii_punctuation() {
            break;
        }
        word_start -= 1;
    }

    // Move end forward to word boundary
    while word_end < len {
        let c = chars[word_end];
        if c.is_whitespace() || c.is_ascii_punctuation() {
            break;
        }
        word_end += 1;
    }

    (word_start, word_end)
}

/// Check if character is a word separator
pub fn is_word_separator(c: char) -> bool {
    c.is_whitespace() || c.is_ascii_punctuation()
}

/// Get text width (stub)
pub fn get_text_width(text: &str, font_size: f32) -> f32 {
    text.len() as f32 * font_size * 0.5
}

/// Get text height (stub)
pub fn get_text_height(font_size: f32) -> f32 {
    font_size
}