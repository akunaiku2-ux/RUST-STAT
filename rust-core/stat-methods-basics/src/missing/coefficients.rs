//! Counting core of `general.missing.pattern_analysis`: given the
//! missing flags of every case, the per-variable missing counts and
//! the distinct patterns with their frequencies. Specification:
//! `docs/literature/missing.md`.

use std::collections::BTreeMap;

/// One distinct missing-value pattern and its frequency.
pub struct PatternRow {
    /// One digit per variable, `1` for missing and `0` for present.
    pub pattern: String,
    /// Variables missing in this pattern.
    pub n_missing: usize,
    /// Cases with this pattern.
    pub frequency: usize,
}

/// The counts of one group of cases.
pub struct PatternSummary {
    /// Cases counted.
    pub n: usize,
    /// Cases without any missing value.
    pub n_complete: usize,
    /// Missing values per variable, in variable order.
    pub variables_missing: Vec<usize>,
    /// Distinct patterns by decreasing frequency, ties by pattern.
    pub patterns: Vec<PatternRow>,
}

/// Counts patterns over `flags`, one row of flags per case and one
/// flag per variable (`true` where the value is missing).
pub fn pattern_summary(flags: &[Vec<bool>]) -> PatternSummary {
    let n_variables = flags.first().map_or(0, Vec::len);
    let mut variables_missing = vec![0usize; n_variables];
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut n_complete = 0usize;
    for row in flags {
        let mut pattern = String::with_capacity(row.len());
        for (index, &missing) in row.iter().enumerate() {
            if missing {
                variables_missing[index] += 1;
                pattern.push('1');
            } else {
                pattern.push('0');
            }
        }
        if pattern.bytes().all(|digit| digit == b'0') {
            n_complete += 1;
        }
        *counts.entry(pattern).or_insert(0) += 1;
    }
    let mut patterns: Vec<PatternRow> = counts
        .into_iter()
        .map(|(pattern, frequency)| PatternRow {
            n_missing: pattern.bytes().filter(|&digit| digit == b'1').count(),
            pattern,
            frequency,
        })
        .collect();
    patterns.sort_by(|a, b| {
        b.frequency
            .cmp(&a.frequency)
            .then_with(|| a.pattern.cmp(&b.pattern))
    });
    PatternSummary {
        n: flags.len(),
        n_complete,
        variables_missing,
        patterns,
    }
}
