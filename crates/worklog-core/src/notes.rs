//! Per-issue and local-project notes validation and reference file exchange (JWD-038, JWD-039).
//!
//! Reference file format (`fixtures/reference-notes.txt`):
//! ```text
//! === DEMO-101 ===
//! Last updated: 2026-12-23T09:00:00Z
//!
//! Note body text...
//! ```

use crate::jira_policy::validate_jira_issue_key;

/// Maximum UTF-8 byte length of a single note body (64 KiB).
pub const MAX_NOTE_BODY_BYTES: usize = 65_536;

/// Maximum UTF-8 byte length of an imported notes file (1 MiB).
pub const MAX_NOTES_FILE_BYTES: usize = 1_048_576;

/// Maximum number of issue sections allowed in one imported notes file.
pub const MAX_NOTES_SECTIONS: usize = 500;

/// Validated note section parsed from or serialized to the reference notes format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceNoteSection {
    pub issue_key: String,
    pub updated_at_utc: String,
    pub body: String,
}

/// Validates a single note body against size bounds and control-character safety.
pub fn validate_note_body(body: &str) -> Result<String, String> {
    if body.len() > MAX_NOTE_BODY_BYTES {
        return Err(format!(
            "Note exceeds maximum size of {} bytes.",
            MAX_NOTE_BODY_BYTES
        ));
    }
    if body.bytes().any(|b| b == 0) {
        return Err("Note must not contain NUL bytes.".to_owned());
    }
    Ok(body.to_owned())
}

/// Parses the reference notes text format with bounded size and validated Jira issue keys.
pub fn parse_reference_notes_file(raw: &str) -> Result<Vec<ReferenceNoteSection>, String> {
    if raw.len() > MAX_NOTES_FILE_BYTES {
        return Err(format!(
            "Notes file exceeds maximum size of {} bytes.",
            MAX_NOTES_FILE_BYTES
        ));
    }
    if raw.bytes().any(|b| b == 0) {
        return Err("Notes file must not contain NUL bytes.".to_owned());
    }

    let normalized = raw.replace("\r\n", "\n");
    let mut sections: Vec<ReferenceNoteSection> = Vec::new();
    let mut current_key: Option<String> = None;
    let mut current_updated = String::new();
    let mut current_lines: Vec<&str> = Vec::new();
    let mut seen_header_meta = false;

    let flush = |sections: &mut Vec<ReferenceNoteSection>,
                 key_opt: &mut Option<String>,
                 updated: &mut String,
                 lines: &mut Vec<&str>|
     -> Result<(), String> {
        if let Some(key) = key_opt.take() {
            let body = lines.join("\n").trim().to_owned();
            validate_note_body(&body)?;
            sections.push(ReferenceNoteSection {
                issue_key: key,
                updated_at_utc: updated.clone(),
                body,
            });
            updated.clear();
            lines.clear();
        }
        Ok(())
    };

    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("=== ") && trimmed.ends_with(" ===") && trimmed.len() > 8 {
            flush(
                &mut sections,
                &mut current_key,
                &mut current_updated,
                &mut current_lines,
            )?;
            if sections.len() >= MAX_NOTES_SECTIONS {
                return Err(format!(
                    "Notes file exceeds maximum of {} issue sections.",
                    MAX_NOTES_SECTIONS
                ));
            }
            let raw_key = &trimmed[4..trimmed.len() - 4];
            let valid_key = validate_jira_issue_key(raw_key)
                .map_err(|e| format!("Invalid issue key in notes header '{raw_key}': {e}"))?;
            current_key = Some(valid_key);
            seen_header_meta = false;
            continue;
        }

        if current_key.is_none() {
            if !trimmed.is_empty() {
                return Err(
                    "Malformed notes file: text appeared before the first '=== ISSUE-KEY ===' header."
                        .to_owned(),
                );
            }
            continue;
        }

        if !seen_header_meta && current_lines.is_empty() {
            if let Some(rest) = trimmed.strip_prefix("Last updated:") {
                current_updated = rest.trim().to_owned();
                seen_header_meta = true;
                continue;
            }
            if trimmed.is_empty() {
                continue;
            }
        }
        seen_header_meta = true;
        current_lines.push(line);
    }

    flush(
        &mut sections,
        &mut current_key,
        &mut current_updated,
        &mut current_lines,
    )?;

    if sections.is_empty() {
        return Err("Notes file contained no valid '=== ISSUE-KEY ===' sections.".to_owned());
    }
    Ok(sections)
}

/// Serializes connection-scoped notes into the reference notes text format.
pub fn serialize_reference_notes_file(sections: &[ReferenceNoteSection]) -> String {
    let mut blocks = Vec::with_capacity(sections.len());
    for s in sections {
        let mut block = format!("=== {} ===\n", s.issue_key);
        if !s.updated_at_utc.is_empty() {
            block.push_str(&format!("Last updated: {}\n", s.updated_at_utc));
        }
        block.push('\n');
        block.push_str(s.body.trim());
        blocks.push(block);
    }
    let mut out = blocks.join("\n\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        parse_reference_notes_file, serialize_reference_notes_file, validate_note_body,
        MAX_NOTES_FILE_BYTES, MAX_NOTE_BODY_BYTES,
    };

    #[test]
    fn parses_and_roundtrips_reference_notes_fixture() {
        let sample = "=== DEMO-101 ===\nLast updated: 2026-12-23T09:00:00Z\n\nSynthetic note for native import/export acceptance. No customer data.\n";
        let parsed = parse_reference_notes_file(sample);
        assert!(parsed.is_ok());
        if let Ok(sections) = parsed {
            assert_eq!(sections.len(), 1);
            assert_eq!(sections[0].issue_key, "DEMO-101");
            assert_eq!(sections[0].updated_at_utc, "2026-12-23T09:00:00Z");
            assert_eq!(
                sections[0].body,
                "Synthetic note for native import/export acceptance. No customer data."
            );
            let serialized = serialize_reference_notes_file(&sections);
            assert_eq!(serialized, sample);
        }
    }

    #[test]
    fn rejects_malformed_headers_invalid_keys_and_oversized_inputs() {
        assert!(parse_reference_notes_file("orphan text without header").is_err());
        assert!(parse_reference_notes_file("=== not a valid key ===\n\nHi").is_err());
        assert!(parse_reference_notes_file("   ").is_err());

        let huge_body = "a".repeat(MAX_NOTE_BODY_BYTES + 1);
        assert!(validate_note_body(&huge_body).is_err());

        let huge_file = format!("=== DEMO-1 ===\n\n{}", "x".repeat(MAX_NOTES_FILE_BYTES));
        assert!(parse_reference_notes_file(&huge_file).is_err());
    }
}
