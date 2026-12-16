//! Exports: the ledger rendered as plain text or as a gothic grimoire.

use std::io::Write;
use std::path::Path;

use anyhow::Result;

use super::database::SentenceRecord;

/// Writes the records as plain text — one sentence per line, oldest last.
/// Returns the number of sentences written.
pub fn export_text(path: &Path, records: &[SentenceRecord]) -> Result<usize> {
    let mut out = String::new();
    for record in records.iter().rev() {
        out.push_str(&record.text);
        out.push('\n');
    }
    let mut file = std::fs::File::create(path)?;
    file.write_all(out.as_bytes())?;
    Ok(records.len())
}

/// Writes the records as Markdown: a header, a favorites section, then
/// the full chronicle grouped under each style. Returns the number of
/// sentences written.
pub fn export_markdown(path: &Path, records: &[SentenceRecord]) -> Result<usize> {
    let mut out = String::new();
    out.push_str("# Master of Fate — the Ledger\n\n");
    out.push_str(&format!(
        "*{} sentences, exported {}.*\n\n",
        records.len(),
        chrono::Utc::now().to_rfc3339()
    ));

    let favorites: Vec<&SentenceRecord> = records.iter().filter(|record| record.favorite).collect();
    if !favorites.is_empty() {
        out.push_str("## Held Dear\n\n");
        for record in favorites.iter().rev() {
            out.push_str(&format!("> {}\n\n", record.text));
        }
    }

    out.push_str("## The Chronicle\n\n");
    for record in records.iter().rev() {
        let mark = if record.favorite { "† " } else { "" };
        out.push_str(&format!(
            "- {}{}\n  *{} · {} · {}*\n",
            mark, record.text, record.style, record.template, record.created_at
        ));
    }

    let mut file = std::fs::File::create(path)?;
    file.write_all(out.as_bytes())?;
    Ok(records.len())
}

/// A timestamped export filename, e.g. `ledger-20261216-143005.txt`.
pub fn export_filename(kind: &str, extension: &str) -> String {
    format!(
        "{}-{}.{}",
        kind,
        chrono::Local::now().format("%Y%m%d-%H%M%S"),
        extension
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fate::FateIntensity;

    fn record(text: &str, style: &str, favorite: bool) -> SentenceRecord {
        SentenceRecord {
            id: 1,
            text: text.to_string(),
            style: style.to_string(),
            template: "written_before".to_string(),
            intensity: FateIntensity::balanced(),
            created_at: "2026-12-16T00:00:00Z".to_string(),
            favorite,
        }
    }

    #[test]
    fn text_export_lists_sentences_bare() {
        let path = std::env::temp_dir().join("mof-export-test.txt");
        let records = vec![
            record("The elder doom.", "Gothic", false),
            record("The newer doom.", "Cosmic", true),
        ];
        let written = export_text(&path, &records).unwrap();
        assert_eq!(written, 2);

        let contents = std::fs::read_to_string(&path).unwrap();
        let mut lines = contents.lines();
        assert_eq!(lines.next(), Some("The newer doom."));
        assert_eq!(lines.next(), Some("The elder doom."));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn markdown_export_has_header_and_favorites() {
        let path = std::env::temp_dir().join("mof-export-test.md");
        let records = vec![
            record("The elder doom.", "Gothic", false),
            record("The newer doom.", "Cosmic", true),
        ];
        let written = export_markdown(&path, &records).unwrap();
        assert_eq!(written, 2);

        let contents = std::fs::read_to_string(&path).unwrap();
        assert!(contents.starts_with("# Master of Fate"));
        assert!(contents.contains("## Held Dear"));
        assert!(contents.contains("> The newer doom."));
        assert!(contents.contains("† The newer doom."));
        assert!(!contents.contains("† The elder doom."));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn filenames_carry_a_timestamp() {
        let name = export_filename("ledger", "txt");
        assert!(name.starts_with("ledger-"));
        assert!(name.ends_with(".txt"));
    }
}
