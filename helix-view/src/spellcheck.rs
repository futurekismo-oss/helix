//! Spellchecking backed by the `typos` dictionary.
//!
//! The dictionary is compiled into the binary as a project dependency. The
//! editor does not invoke an external `typos` process at runtime.
//!
//! `typos` only flags words it knows are misspellings. Unknown words, names
//! and identifiers are left alone, which keeps the feature usable on source
//! code. Tokenization also skips URLs, e-mail addresses, hex literals and
//! similar tokens that `typos` ignores.
//!
//! The dictionary is a list of known corrections, so it misses typo variants
//! that nobody listed, for example `helllo`. For those, a conservative
//! supplement checks words against the correction vocabulary itself: a word
//! is flagged only when a repeated-letter fix, or a single transposition,
//! produces exactly one known valid word.

use std::borrow::Cow;
use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

use helix_event::register_hook;
use typos::tokens::{Case, Tokenizer};
use typos::Status;
use unicase::UniCase;

use crate::events::ConfigDidChange;

/// A misspelled word found in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpellTypo {
    /// The range of the typo in character indices.
    pub range: Range<usize>,
    /// The misspelled word as it appears in the document.
    pub typo: String,
    /// Suggested corrections. Empty when `typos` knows the word is invalid
    /// but has no correction for it.
    pub corrections: Vec<String>,
}

impl SpellTypo {
    pub fn message(&self) -> String {
        match self.corrections.as_slice() {
            [] => format!("misspelling '{}'", self.typo),
            [correction] => format!("'{}' should be '{}'", self.typo, correction),
            corrections => format!(
                "'{}' should be one of: {}",
                self.typo,
                corrections.join(", ")
            ),
        }
    }
}

/// Dictionary backed by the static table from `typos-dict`.
///
/// This follows the built-in dictionary used by `typos-cli`, without locale
/// based variants.
#[derive(Debug, Default)]
struct BuiltInDictionary;

impl typos::Dictionary for BuiltInDictionary {
    fn correct_ident<'s>(&'s self, ident: typos::tokens::Identifier<'_>) -> Option<Status<'s>> {
        // Identifiers that the `typos` dictionary would otherwise split into
        // words it flags. Kept in sync with `typos-cli`.
        match ident.token() {
            "O_WRONLY" => Some(Status::Valid),
            "dBA" => Some(Status::Valid),
            "HashiCorp" => Some(Status::Valid),
            _ => None,
        }
    }

    fn correct_word<'s>(&'s self, word: typos::tokens::Word<'_>) -> Option<Status<'s>> {
        if word.case() == Case::None {
            return None;
        }

        let Some(corrections) = typos_dict::WORD.find(&UniCase::new(word.token())).copied() else {
            // Unknown word. `typos` treats it as possibly valid instead of
            // flagging every word it does not know. The supplement below
            // only fires for narrow typo patterns with a unique fix.
            return supplement_correction(word.token()).map(|correction| {
                let mut status = Status::Corrections(vec![Cow::Owned(correction)]);
                for correction in status.corrections_mut() {
                    case_correct(correction, word.case());
                }
                status
            });
        };

        let mut status = if corrections.is_empty() {
            Status::Invalid
        } else {
            Status::Corrections(
                corrections
                    .iter()
                    .map(|correction| Cow::Borrowed(*correction))
                    .collect(),
            )
        };
        for correction in status.corrections_mut() {
            case_correct(correction, word.case());
        }
        Some(status)
    }
}

/// Every correction in the `typos` dictionary, used as a vocabulary of
/// valid words for the supplement below.
static VALID_WORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    typos_dict::WORD
        .map
        .values()
        .flat_map(|corrections| corrections.iter().copied())
        .collect()
});

fn add_candidate(candidates: &mut Vec<String>, candidate: String) {
    if VALID_WORDS.contains(candidate.as_str()) && !candidates.contains(&candidate) {
        candidates.push(candidate);
    }
}

/// Find a correction for a word the dictionary does not know.
///
/// Only two narrow patterns are considered, and only when they produce
/// exactly one valid word: fixing a repeated letter (collapsing or doubling
/// a letter run), or a single transposition of adjacent letters. This
/// catches variants missing from the dictionary such as `helllo` without
/// flagging ordinary identifiers.
fn supplement_correction(token: &str) -> Option<String> {
    if token.len() < 4 || !token.is_ascii() {
        return None;
    }
    let word = token.to_ascii_lowercase();
    if !word.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    if VALID_WORDS.contains(word.as_str()) {
        return None;
    }

    let chars: Vec<char> = word.chars().collect();
    let mut candidates: Vec<String> = Vec::new();

    // Repeated letter fixes: change each run to one or two copies, and
    // double each single letter once.
    let mut start = 0;
    while start < chars.len() {
        let mut end = start + 1;
        while end < chars.len() && chars[end] == chars[start] {
            end += 1;
        }
        let run = end - start;
        if run >= 2 {
            for replacement in [1usize, 2] {
                if replacement != run {
                    let mut candidate = String::with_capacity(word.len());
                    candidate.extend(&chars[..start]);
                    for _ in 0..replacement {
                        candidate.push(chars[start]);
                    }
                    candidate.extend(&chars[end..]);
                    add_candidate(&mut candidates, candidate);
                }
            }
        } else {
            let mut candidate = String::with_capacity(word.len() + 1);
            candidate.extend(&chars[..=start]);
            candidate.push(chars[start]);
            candidate.extend(&chars[start + 1..]);
            add_candidate(&mut candidates, candidate);
        }
        start = end;
    }
    if candidates.len() > 1 {
        return None;
    }
    if candidates.len() == 1 {
        return candidates.into_iter().next();
    }

    // Single transpositions of adjacent letters.
    for index in 0..chars.len().saturating_sub(1) {
        if chars[index] == chars[index + 1] {
            continue;
        }
        let mut candidate = chars.clone();
        candidate.swap(index, index + 1);
        add_candidate(&mut candidates, candidate.into_iter().collect());
    }
    if candidates.len() == 1 {
        candidates.into_iter().next()
    } else {
        None
    }
}

fn case_correct(correction: &mut Cow<'_, str>, case: Case) {
    if correction.is_empty() {
        return;
    }
    match case {
        Case::Lower | Case::None => (),
        Case::Title => {
            if correction.as_bytes()[0].is_ascii() {
                correction.to_mut()[0..1].make_ascii_uppercase();
            } else {
                let mut chars = correction.chars();
                let mut corrected = String::with_capacity(correction.len());
                corrected.extend(chars.next().unwrap().to_uppercase());
                corrected.push_str(chars.as_str());
                *correction = corrected.into();
            }
        }
        Case::Upper => {
            if correction.is_ascii() {
                correction.to_mut().make_ascii_uppercase();
            } else {
                *correction = correction.to_uppercase().into();
            }
        }
    }
}

/// Find known misspellings in `text`.
///
/// Returned ranges use character indices, matching the ranges used for
/// selections and diagnostics elsewhere in Helix.
pub fn check(text: &str) -> Vec<SpellTypo> {
    let tokenizer = Tokenizer::new();
    let dictionary = BuiltInDictionary;

    let mut typos = Vec::new();
    // `typos` reports byte offsets in ascending order. Track the matching
    // character offset so each typo only counts the characters since the
    // previous typo.
    let mut last_byte = 0;
    let mut last_char = 0;
    for typo in typos::check_str(text, &tokenizer, &dictionary) {
        let span = typo.span();
        last_char += text[last_byte..span.start].chars().count();

        let typo_text = typo.typo.into_owned();
        let char_len = typo_text.chars().count();
        let corrections = match typo.corrections {
            Status::Corrections(corrections) => corrections
                .into_iter()
                .map(|correction| correction.into_owned())
                .collect(),
            Status::Valid | Status::Invalid => Vec::new(),
        };

        typos.push(SpellTypo {
            range: last_char..last_char + char_len,
            typo: typo_text,
            corrections,
        });

        last_char += char_len;
        last_byte = span.end;
    }
    typos
}

pub(crate) fn register_hooks() {
    register_hook!(move |event: &mut ConfigDidChange<'_>| {
        if event.old.spellcheck != event.new.spellcheck {
            for doc in event.editor.documents_mut() {
                doc.set_spellcheck_enabled(event.new.spellcheck);
            }
        }
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_known_misspellings() {
        let typos = check("the finallizes and teh end");

        assert_eq!(typos.len(), 2);
        assert_eq!(typos[0].typo, "finallizes");
        assert_eq!(typos[0].range, 4..14);
        assert_eq!(typos[0].corrections, ["finalizes"]);
        assert_eq!(typos[1].typo, "teh");
        assert_eq!(typos[1].range, 19..22);
        assert_eq!(typos[1].corrections, ["the"]);
    }

    #[test]
    fn leaves_unknown_words_alone() {
        assert!(check("hello xyzzyworld grapheme").is_empty());
    }

    #[test]
    fn flags_repeated_letter_typos_missing_from_the_dictionary() {
        // `helllo` is not a key in `typos-dict`, so this comes from the
        // supplement in `correct_word`.
        let typos = check("helllo writting");

        assert_eq!(typos.len(), 2);
        assert_eq!(typos[0].typo, "helllo");
        assert_eq!(typos[0].corrections, ["hello"]);
        assert_eq!(typos[1].typo, "writting");
        assert_eq!(typos[1].corrections, ["writing"]);
    }

    #[test]
    fn supplement_leaves_code_words_alone() {
        assert!(check("serde auth token cache").is_empty());
    }

    #[test]
    fn ranges_are_character_indices() {
        let typos = check("café teh");

        assert_eq!(typos.len(), 1);
        assert_eq!(typos[0].typo, "teh");
        assert_eq!(typos[0].range, 5..8);
    }

    #[test]
    fn corrections_keep_the_word_case() {
        let typos = check("Teh TEH");

        assert_eq!(typos.len(), 2);
        assert_eq!(typos[0].corrections, ["The"]);
        assert_eq!(typos[1].corrections, ["THE"]);
    }

    #[test]
    fn formats_messages() {
        let typo = SpellTypo {
            range: 0..3,
            typo: "teh".to_owned(),
            corrections: vec!["the".to_owned()],
        };
        assert_eq!(typo.message(), "'teh' should be 'the'");

        let typo = SpellTypo {
            range: 0..3,
            typo: "teh".to_owned(),
            corrections: Vec::new(),
        };
        assert_eq!(typo.message(), "misspelling 'teh'");
    }
}
