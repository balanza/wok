use std::cmp;

#[derive(Debug, Clone)]
pub struct FuzzyMatch {
    pub text: String,
    pub score: f64,
}

pub struct FuzzySearcher {
    jaro_threshold: f64,
}

impl FuzzySearcher {
    pub fn new(jaro_threshold: f64) -> Self {
        Self { jaro_threshold }
    }

    pub fn search(&self, query: &str, candidates: &[String]) -> Vec<FuzzyMatch> {
        let mut matches: Vec<FuzzyMatch> = candidates
            .iter()
            .filter_map(|candidate| {
                if let Some(score) = self.fuzzy_match(query, candidate) {
                    Some(FuzzyMatch {
                        text: candidate.clone(),
                        score,
                    })
                } else {
                    None
                }
            })
            .collect();

        // Sort by score (higher is better)
        matches.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

        self.decide_match(&matches)
    }

    fn decide_match(&self, ordered_matches: &Vec<FuzzyMatch>) -> Vec<FuzzyMatch> {
        if ordered_matches.len() <= 1 {
            return ordered_matches.clone();
        }

        // If the first match has a score of 1.0, just return it
        if let Some(first_match) = ordered_matches.first() {
            if first_match.score >= 0.99 {
                return vec![first_match.clone()];
            }
        }

        // if the first match has a score > 0.9 and it's 20% more than the second match,
        // we can consider it a strong match
        if let Some(first_match) = ordered_matches.first() {
            if let Some(second_match) = ordered_matches.get(1) {
                if first_match.score > 0.9 && first_match.score >= second_match.score * 1.2 {
                    return vec![first_match.clone()];
                }
            }
        }

        ordered_matches.clone()
    }

    fn fuzzy_match(&self, query: &str, candidate: &str) -> Option<f64> {
        let query_lower = query.to_lowercase();
        let candidate_lower = candidate.to_lowercase();

        // First check: exact match
        if query_lower == candidate_lower {
            return Some(1.0); // Exact match gets the highest score
        }

        // Second check: subsequence matching (characters in order)
        if self.is_subsequence(&query_lower, &candidate_lower) {
            let jaro_score = self.jaro_similarity(&query_lower, &candidate_lower);
            // Direct subsequence match gets a high base score
            return Some(jaro_score);
        }

        // Third check: Jaro similarity for "close" matches
        let jaro_score = self.jaro_similarity(&query_lower, &candidate_lower);
        if jaro_score >= self.jaro_threshold {
            Some(jaro_score)
        } else {
            None
        }
    }

    fn is_subsequence(&self, query: &str, candidate: &str) -> bool {
        let mut query_chars = query.chars().peekable();
        let mut candidate_chars = candidate.chars();

        while let Some(query_char) = query_chars.peek() {
            let mut found = false;
            for candidate_char in candidate_chars.by_ref() {
                if *query_char == candidate_char {
                    query_chars.next();
                    found = true;
                    break;
                }
            }
            if !found {
                return false;
            }
        }

        query_chars.peek().is_none()
    }

    fn jaro_similarity(&self, s1: &str, s2: &str) -> f64 {
        if s1 == s2 {
            return 1.0;
        }

        let s1_chars: Vec<char> = s1.chars().collect();
        let s2_chars: Vec<char> = s2.chars().collect();

        let len1 = s1_chars.len();
        let len2 = s2_chars.len();

        if len1 == 0 || len2 == 0 {
            return 0.0;
        }

        let match_window = cmp::max(len1, len2) / 2;
        let match_window = if match_window > 0 {
            match_window - 1
        } else {
            0
        };

        let mut s1_matches = vec![false; len1];
        let mut s2_matches = vec![false; len2];

        let mut matches = 0;

        // Find matches
        for i in 0..len1 {
            let start = if i >= match_window {
                i - match_window
            } else {
                0
            };
            let end = cmp::min(i + match_window + 1, len2);

            for j in start..end {
                if s2_matches[j] || s1_chars[i] != s2_chars[j] {
                    continue;
                }
                s1_matches[i] = true;
                s2_matches[j] = true;
                matches += 1;
                break;
            }
        }

        if matches == 0 {
            return 0.0;
        }

        // Count transpositions
        let mut transpositions = 0;
        let mut k = 0;

        for i in 0..len1 {
            if !s1_matches[i] {
                continue;
            }
            while !s2_matches[k] {
                k += 1;
            }
            if s1_chars[i] != s2_chars[k] {
                transpositions += 1;
            }
            k += 1;
        }

        let jaro = (matches as f64 / len1 as f64
            + matches as f64 / len2 as f64
            + (matches - transpositions / 2) as f64 / matches as f64)
            / 3.0;

        jaro
    }
}

// Convenience function for simple usage
pub fn fuzzy_search(query: &str, candidates: &[String]) -> Vec<String> {
    let searcher = FuzzySearcher::new(0.6); // Default threshold
    searcher
        .search(query, candidates)
        .into_iter()
        .map(|m| m.text)
        .collect()
}

// fzf-style scoring constants (same values as fzf's algo.go)
const SCORE_MATCH: i32 = 16;
const SCORE_GAP_START: i32 = -3;
const SCORE_GAP_EXTENSION: i32 = -1;
const BONUS_START: i32 = 10;
const BONUS_DELIMITER: i32 = 9;
const BONUS_BOUNDARY: i32 = 8;
const BONUS_CAMEL_123: i32 = 7;
const BONUS_CONSECUTIVE: i32 = 4;
const BONUS_FIRST_CHAR_MULTIPLIER: i32 = 2;

/// Score `candidate` against `query` the way fzf does: every query char must
/// appear in order (case-insensitive); matches at the start, after `/`, after
/// `-_. ` or at camelCase/digit boundaries score higher, consecutive matches
/// beat scattered ones, and gaps cost points. None when it does not match.
pub fn fzf_score(query: &str, candidate: &str) -> Option<i32> {
    let lower = |ch: &char| ch.to_lowercase().next().unwrap_or(*ch);
    let q: Vec<char> = query.chars().map(|ch| lower(&ch)).collect();
    let orig: Vec<char> = candidate.chars().collect();
    let c: Vec<char> = orig.iter().map(lower).collect();

    if q.is_empty() {
        return Some(0);
    }

    let bonus: Vec<i32> = (0..orig.len())
        .map(|j| {
            if j == 0 {
                return BONUS_START;
            }
            let (prev, ch) = (orig[j - 1], orig[j]);
            match prev {
                '/' => BONUS_DELIMITER,
                '-' | '_' | '.' | ' ' => BONUS_BOUNDARY,
                _ if prev.is_lowercase() && ch.is_uppercase() => BONUS_CAMEL_123,
                _ if prev.is_alphabetic() && ch.is_ascii_digit() => BONUS_CAMEL_123,
                _ => 0,
            }
        })
        .collect();

    // row[j]: best score with the current query char matched at candidate[j]
    let mut row: Vec<Option<i32>> = c
        .iter()
        .zip(&bonus)
        .map(|(ch, b)| (*ch == q[0]).then(|| SCORE_MATCH + b * BONUS_FIRST_CHAR_MULTIPLIER))
        .collect();

    for &qc in &q[1..] {
        let mut next = vec![None; c.len()];
        // Best previous match at k <= j-2, already charged for the gap to j
        let mut gapped: Option<i32> = None;
        for j in 1..c.len() {
            if j >= 2 {
                gapped = gapped
                    .map(|s| s + SCORE_GAP_EXTENSION)
                    .max(row[j - 2].map(|s| s + SCORE_GAP_START));
            }
            if c[j] != qc {
                continue;
            }
            let consecutive = row[j - 1].map(|s| s + SCORE_MATCH + bonus[j].max(BONUS_CONSECUTIVE));
            let after_gap = gapped.map(|s| s + SCORE_MATCH + bonus[j]);
            next[j] = consecutive.max(after_gap);
        }
        row = next;
    }

    row.into_iter().flatten().max()
}

/// Keep the candidates that fzf-match `query`, best first; ties go to the
/// shorter, then alphabetically lower candidate. An empty query keeps every
/// candidate in its original order.
pub fn fzf_rank(query: &str, candidates: &[String]) -> Vec<String> {
    if query.is_empty() {
        return candidates.to_vec();
    }
    let mut scored: Vec<(i32, &String)> = candidates
        .iter()
        .filter_map(|c| fzf_score(query, c).map(|s| (s, c)))
        .collect();
    scored.sort_by(|(sa, a), (sb, b)| sb.cmp(sa).then(a.len().cmp(&b.len())).then(a.cmp(b)));
    scored.into_iter().map(|(_, c)| c.clone()).collect()
}

// Example usage and tests
#[cfg(test)]
mod tests {
    use super::*;

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_fzf_rank_substring_after_org() {
        let candidates = strings(&[
            "zextras/infra-k3s-charts",
            "gjed/infra",
            "zextras/infra-k3s",
            "zextras/carbonio-mailbox",
        ]);
        assert_eq!(
            fzf_rank("infra-k", &candidates),
            strings(&["zextras/infra-k3s", "zextras/infra-k3s-charts"])
        );
    }

    #[test]
    fn test_fzf_rank_subsequence_and_case() {
        let candidates = strings(&["zextras/infra-k3s", "zextras/carbonio-mailbox"]);
        assert_eq!(
            fzf_rank("IK3S", &candidates),
            strings(&["zextras/infra-k3s"])
        );
        assert!(fzf_rank("k3si", &candidates).is_empty());
    }

    #[test]
    fn test_fzf_rank_prefers_boundaries_and_runs() {
        // "wok" as a whole name beats "w", "o", "k" scattered in a word
        let candidates = strings(&["gjed/flowbook", "balanza/wok"]);
        assert_eq!(fzf_rank("wok", &candidates)[0], "balanza/wok");
        // A match right after `/` beats one in the middle of a word
        let candidates = strings(&["org/xmail", "org/mailx"]);
        assert_eq!(fzf_rank("mail", &candidates)[0], "org/mailx");
    }

    #[test]
    fn test_fzf_rank_empty_query_keeps_order() {
        let candidates = strings(&["b/b", "a/a"]);
        assert_eq!(fzf_rank("", &candidates), candidates);
    }

    #[test]
    fn test_subsequence_matching() {
        let searcher = FuzzySearcher::new(0.6);

        // Test basic subsequence matching
        assert!(searcher.is_subsequence("abc", "aabbcc"));
        assert!(searcher.is_subsequence("abc", "axbxcx"));
        assert!(searcher.is_subsequence("abc", "abcdef"));
        assert!(!searcher.is_subsequence("abc", "acb"));
        assert!(!searcher.is_subsequence("abc", "ab"));
    }

    #[test]
    fn test_fuzzy_search() {
        let candidates = vec![
            "hello world".to_string(),
            "helloworld".to_string(),
            "help".to_string(),
            "world".to_string(),
            "rust programming".to_string(),
            "programming".to_string(),
            "program".to_string(),
            "progress".to_string(),
        ];

        let results = fuzzy_search("prog", &candidates);

        // Should match "program", "programming", "progress" due to subsequence
        assert!(results.contains(&"program".to_string()));
        assert!(results.contains(&"programming".to_string()));
        assert!(results.contains(&"progress".to_string()));
    }

    #[test]
    fn test_with_scores() {
        let searcher = FuzzySearcher::new(0.5);
        let candidates = vec![
            "test".to_string(),
            "best".to_string(),
            "rest".to_string(),
            "testing".to_string(),
        ];

        let results = searcher.search("test", &candidates);

        // "test" should have the highest score (exact match)
        assert!(!results.is_empty());
        assert_eq!(results[0].text, "test");
        assert!(results[0].score > 0.9);
    }
}
