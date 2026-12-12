//! Flat JSON object reader for newline-delimited transaction logs.
//!
//! Indexer logs are flat: every record is one object of string or numeric
//! scalars. A small hand-written parser keeps the build dependency free and
//! makes the accepted format explicit.

use std::collections::BTreeMap;
use std::io::{self, BufRead};

/// Failure modes for a single JSONL line.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// Braces or quotes do not balance.
    Unbalanced,
    /// A key has no matching value.
    MissingValue(String),
    /// The line is empty or whitespace only.
    Empty,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Unbalanced => write!(f, "unbalanced braces or quotes"),
            ParseError::MissingValue(key) => write!(f, "key without value: {key}"),
            ParseError::Empty => write!(f, "empty record"),
        }
    }
}

/// Parse one flat JSON object into its scalar fields.
///
/// Nested objects and arrays are rejected: the tracker only needs `address`
/// and `nonce` and refuses to guess at richer payloads.
pub fn parse_object(line: &str) -> Result<BTreeMap<String, String>, ParseError> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    let inner = trimmed
        .strip_prefix('{')
        .and_then(|rest| rest.strip_suffix('}'))
        .ok_or(ParseError::Unbalanced)?;

    let mut fields = BTreeMap::new();
    for chunk in split_top_level(inner)? {
        if chunk.trim().is_empty() {
            continue;
        }
        let (raw_key, raw_value) = chunk
            .split_once(':')
            .ok_or_else(|| ParseError::MissingValue(chunk.clone()))?;
        let key = unquote(raw_key.trim())?;
        let value = unquote(raw_value.trim())?;
        fields.insert(key, value);
    }
    Ok(fields)
}

fn split_top_level(inner: &str) -> Result<Vec<String>, ParseError> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_string = false;
    let mut escaped = false;
    for ch in inner.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_string => {
                current.push(ch);
                escaped = true;
            }
            '"' => {
                in_string = !in_string;
                current.push(ch);
            }
            ',' if !in_string => {
                parts.push(current.clone());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if in_string {
        return Err(ParseError::Unbalanced);
    }
    parts.push(current);
    Ok(parts)
}

fn unquote(token: &str) -> Result<String, ParseError> {
    if token.starts_with('{') || token.starts_with('[') {
        return Err(ParseError::Unbalanced);
    }
    match token.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')) {
        Some(value) => Ok(value.replace("\\\"", "\"")),
        None => Ok(token.to_string()),
    }
}

/// Read every non-blank line from a buffered reader and parse it.
pub fn read_records<R: BufRead>(
    reader: R,
) -> io::Result<Vec<Result<BTreeMap<String, String>, ParseError>>> {
    let mut records = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        records.push(parse_object(&line));
    }
    Ok(records)
}
