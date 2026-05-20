//! Word error rate for scoring transcription output against a reference.

/// Normalize text for comparison: lowercase, drop punctuation, split on
/// whitespace. Casing and punctuation differences should not count as errors.
pub fn normalize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c.is_whitespace() {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .map(|s| s.to_string())
        .collect()
}

/// Word error rate: word-level edit distance divided by the reference length.
/// 0.0 is a perfect match; 1.0 means every reference word was wrong.
pub fn word_error_rate(reference: &str, hypothesis: &str) -> f64 {
    let reference = normalize(reference);
    let hypothesis = normalize(hypothesis);

    if reference.is_empty() {
        return if hypothesis.is_empty() { 0.0 } else { 1.0 };
    }

    edit_distance(&reference, &hypothesis) as f64 / reference.len() as f64
}

/// Levenshtein edit distance over word tokens.
fn edit_distance(a: &[String], b: &[String]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr: Vec<usize> = vec![0; b.len() + 1];

    for (i, a_word) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, b_word) in b.iter().enumerate() {
            let substitution = if a_word == b_word { 0 } else { 1 };
            curr[j + 1] = (prev[j] + substitution)
                .min(prev[j + 1] + 1)
                .min(curr[j] + 1);
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn normalize_strips_case_and_punctuation() {
        assert_eq!(normalize("Hello, World!"), vec!["hello", "world"]);
    }

    #[test]
    fn identical_text_scores_zero() {
        assert!(close(word_error_rate("the cat sat", "the cat sat"), 0.0));
    }

    #[test]
    fn punctuation_and_case_do_not_count() {
        assert!(close(word_error_rate("The cat sat.", "the cat sat"), 0.0));
    }

    #[test]
    fn one_substitution_in_three_words() {
        assert!(close(word_error_rate("the cat sat", "the dog sat"), 1.0 / 3.0));
    }

    #[test]
    fn one_deletion_in_three_words() {
        assert!(close(word_error_rate("the cat sat", "the cat"), 1.0 / 3.0));
    }

    #[test]
    fn empty_reference_and_hypothesis() {
        assert!(close(word_error_rate("", ""), 0.0));
        assert!(close(word_error_rate("", "extra"), 1.0));
        assert!(close(word_error_rate("hello", ""), 1.0));
    }
}
