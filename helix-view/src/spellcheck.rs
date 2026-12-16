//! Spellchecking backed by the `typos` dictionary.
//!
//! The dictionary is compiled into the binary as a project dependency. The
//! editor does not invoke an external `typos` process at runtime.
//!
//! `typos` only flags words it knows are misspellings. Unknown words, names
//! and identifiers are left alone, which keeps the feature usable on source
//! code. Tokenization also skips URLs, e-mail addresses, hex literals and
//! similar tokens that `typos` ignores.

use std::borrow::Cow;
use std::ops::Range;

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
            // flagging every word it does not know.
            return None;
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
