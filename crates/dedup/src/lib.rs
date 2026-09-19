use sha2::{Digest, Sha256};
use std::collections::HashSet;

/// Exact + normalized hashing (spec §17).
pub fn exact_hash(text: &str) -> String {
    hex_of(text.as_bytes())
}

pub fn normalized_hash(text: &str) -> String {
    let norm: String = text
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    hex_of(norm.as_bytes())
}

fn hex_of(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

pub mod hex {
    pub fn encode(bytes: impl AsRef<[u8]>) -> String {
        bytes
            .as_ref()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect()
    }
}

/// 64-bit SimHash over token hashes for near-duplicate detection.
pub fn simhash(text: &str) -> u64 {
    let mut v = [0i32; 64];
    for tok in text.to_lowercase().split_whitespace() {
        let mut h = Sha256::new();
        h.update(tok.as_bytes());
        let d = h.finalize();
        let mut bits = [0u8; 8];
        bits.copy_from_slice(&d[..8]);
        let x = u64::from_le_bytes(bits);
        for (i, slot) in v.iter_mut().enumerate() {
            if (x >> i) & 1 == 1 {
                *slot += 1;
            } else {
                *slot -= 1;
            }
        }
    }
    let mut out = 0u64;
    for (i, slot) in v.iter().enumerate() {
        if *slot > 0 {
            out |= 1 << i;
        }
    }
    out
}

pub fn simhash_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

/// Jaccard over word 3-grams.
pub fn ngram_overlap(a: &str, b: &str, n: usize) -> f64 {
    let grams = |t: &str| -> HashSet<String> {
        let lowered = t.to_lowercase();
        let w: Vec<&str> = lowered.split_whitespace().collect();
        w.windows(n.max(1))
            .map(|s| s.join(" "))
            .collect::<HashSet<_>>()
    };
    let ga = grams(a);
    let gb = grams(b);
    if ga.is_empty() || gb.is_empty() {
        return 0.0;
    }
    let inter = ga.intersection(&gb).count() as f64;
    let union = ga.union(&gb).count() as f64;
    inter / union
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginalityClass {
    Original,
    MostlyOriginal,
    PartiallyRewritten,
    NearDuplicate,
    Duplicate,
    Syndicated,
}

impl OriginalityClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::MostlyOriginal => "Mostly Original",
            Self::PartiallyRewritten => "Partially Rewritten",
            Self::NearDuplicate => "Near Duplicate",
            Self::Duplicate => "Duplicate",
            Self::Syndicated => "Syndicated",
        }
    }

    /// Score contribution 0..1 (1 = fully original).
    pub fn score(&self) -> f64 {
        match self {
            Self::Original => 1.0,
            Self::MostlyOriginal => 0.8,
            Self::PartiallyRewritten => 0.55,
            Self::NearDuplicate => 0.3,
            Self::Duplicate => 0.05,
            Self::Syndicated => 0.4,
        }
    }
}

pub fn classify_originality(exact: bool, sim_distance: u32, overlap: f64) -> OriginalityClass {
    if exact {
        return OriginalityClass::Duplicate;
    }
    if sim_distance <= 3 || overlap > 0.85 {
        return OriginalityClass::NearDuplicate;
    }
    if overlap > 0.6 {
        return OriginalityClass::PartiallyRewritten;
    }
    if overlap > 0.35 {
        return OriginalityClass::MostlyOriginal;
    }
    OriginalityClass::Original
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_texts_are_duplicates() {
        let t = "tokio scheduling work stealing executor";
        assert_eq!(exact_hash(t), exact_hash(t));
        let d = simhash_distance(simhash(t), simhash(t));
        assert_eq!(d, 0);
        assert!(matches!(
            classify_originality(true, 0, 1.0),
            OriginalityClass::Duplicate
        ));
    }

    #[test]
    fn unrelated_texts_are_original() {
        let a = "postgres deadlock row lock transaction isolation";
        let b = "sourdough starter hydration fermentation schedule";
        let o = ngram_overlap(a, b, 3);
        assert!(o < 0.35);
        let cls = classify_originality(false, simhash_distance(simhash(a), simhash(b)), o);
        assert_eq!(cls, OriginalityClass::Original);
    }
}
