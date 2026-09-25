//! Parses plain-text shelf ledgers into dated [`Entry`] values.
//!
//! [`parse`] preserves event order and reports the first syntax error. Deciding
//! whether those events form a valid book history belongs to shelf-state logic.

mod types;

pub use types::{Entry, Event, ParseError};

use chrono::NaiveDate;

/// Parses shelf ledger text into entries in file order.
///
/// Comments are ignored, unindented blank lines separate entries, and indented
/// lines become the preceding entry's description. Keywords are ASCII
/// case-insensitive. Parsing checks syntax only, not whether event sequences
/// are valid for a book.
///
/// # Errors
///
/// Returns the first syntax error, including its 1-based source line number.
///
/// # Examples
///
/// ```
/// use shelf::parsing::{parse, Event};
///
/// let shelf_text = r#"
/// 2026-09-23 Add "Good Omens" by "Terry Pratchett", "Neil Gaiman" to Fiction:Fantasy
///
/// 2026-09-24 Start "Good Omens"
/// "#;
/// let entries = parse(shelf_text).unwrap();
///
/// assert_eq!(entries[0].event, Event::Add {
///     title: "Good Omens".into(),
///     authors: vec!["Terry Pratchett".into(), "Neil Gaiman".into()],
///     category: "Fiction:Fantasy".into(),
/// });
/// assert_eq!(entries[1].event, Event::Start {
///     title: "Good Omens".into(),
/// });
/// ```
pub fn parse(input: &str) -> Result<Vec<Entry>, ParseError> {
    let mut entries = Vec::new();
    let mut current: Option<Entry> = None;

    // Keep physical line numbers intact when filtering comments for diagnostics.
    input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.starts_with('#'))
        .try_for_each(|(index, line)| {
            let line_number = index + 1;
            if line.is_empty() {
                entries.extend(current.take());
                return Ok(());
            }
            if line.starts_with([' ', '\t']) {
                append_description(&mut current, line, line_number)?;
                return Ok(());
            }

            // An event also closes the previous entry when there is no blank separator.
            entries.extend(current.replace(parse_entry(line, line_number)?));
            Ok(())
        })?;

    entries.extend(current);
    Ok(entries)
}

fn parse_entry(line: &str, line_number: usize) -> Result<Entry, ParseError> {
    let header = line.trim_end_matches([' ', '\t']);
    let (date_text, after_date) =
        header
            .split_once(char::is_whitespace)
            .ok_or_else(|| ParseError {
                line: line_number,
                message: "expected a date followed by an event".into(),
            })?;
    let date = NaiveDate::parse_from_str(date_text, "%Y-%m-%d").map_err(|_| ParseError {
        line: line_number,
        message: "invalid date".into(),
    })?;

    let after_date = after_date.trim_start_matches(char::is_whitespace);
    let (keyword, after_keyword) =
        after_date
            .split_once(char::is_whitespace)
            .ok_or_else(|| ParseError {
                line: line_number,
                message: "expected an event and a quoted title".into(),
            })?;
    let input = after_keyword.trim_start_matches(char::is_whitespace);
    let (event, remaining) = match keyword.to_ascii_lowercase().as_str() {
        "add" => parse_add(input, line_number)?,
        "start" => parse_start(input, line_number)?,
        "read" => parse_read(input, line_number)?,
        "remove" => parse_remove(input, line_number)?,
        "dnf" => parse_dnf(input, line_number)?,
        _ => {
            return Err(ParseError {
                line: line_number,
                message: format!("unknown event: {keyword}"),
            });
        }
    };
    if !remaining.is_empty() {
        return Err(ParseError {
            line: line_number,
            message: "unexpected text after the event".into(),
        });
    }
    Ok(Entry {
        date,
        description: None,
        event,
    })
}

fn parse_add(input: &str, line: usize) -> Result<(Event, &str), ParseError> {
    let (title, rest) = parse_quoted(input, line)?;
    let rest = require_space(rest, line)?;
    let rest = strip_keyword(rest, "by").ok_or_else(|| ParseError {
        line,
        message: "expected 'by' after the title".into(),
    })?;
    let rest = require_space(rest, line)?;
    let (first_author, mut rest) = parse_quoted(rest, line)?;
    let mut authors = vec![first_author];
    loop {
        let after_author = rest.trim_start_matches([' ', '\t']);
        let Some(after_comma) = after_author.strip_prefix(',') else {
            break;
        };
        let (author, remaining) = parse_quoted(after_comma.trim_start_matches([' ', '\t']), line)?;
        authors.push(author);
        rest = remaining;
    }

    let (category, remaining) = if rest.is_empty() {
        ("unknown".to_owned(), rest)
    } else {
        let rest = require_space(rest, line)?;
        let rest = strip_keyword(rest, "to").ok_or_else(|| ParseError {
            line,
            message: "expected 'to' after the authors".into(),
        })?;
        let rest = require_space(rest, line)?;
        // Leave any text after the category for parse_entry to reject.
        let category_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (category, remaining) = rest.split_at(category_end);
        if category.contains('"') {
            return Err(ParseError {
                line,
                message: "category must be a single unquoted token".into(),
            });
        }
        (category.to_owned(), remaining)
    };
    Ok((
        Event::Add {
            title,
            authors,
            category,
        },
        remaining,
    ))
}

fn parse_start(input: &str, line: usize) -> Result<(Event, &str), ParseError> {
    let (title, remaining) = parse_quoted(input, line)?;
    Ok((Event::Start { title }, remaining))
}

fn parse_read(input: &str, line: usize) -> Result<(Event, &str), ParseError> {
    let (title, remaining) = parse_quoted(input, line)?;
    Ok((Event::Read { title }, remaining))
}

fn parse_remove(input: &str, line: usize) -> Result<(Event, &str), ParseError> {
    let (title, remaining) = parse_quoted(input, line)?;
    Ok((Event::Remove { title }, remaining))
}

fn parse_dnf(input: &str, line: usize) -> Result<(Event, &str), ParseError> {
    let (title, remaining) = parse_quoted(input, line)?;
    Ok((Event::Dnf { title }, remaining))
}

fn append_description(
    current: &mut Option<Entry>,
    line: &str,
    line_number: usize,
) -> Result<(), ParseError> {
    let text = line.trim_start_matches([' ', '\t']);
    if text.is_empty() && current.is_none() {
        return Ok(());
    }
    let entry = current.as_mut().ok_or_else(|| ParseError {
        line: line_number,
        message: "description without an entry".into(),
    })?;
    // Even an indented blank line contributes a line break to the description.
    if let Some(description) = &mut entry.description {
        description.push('\n');
        description.push_str(text);
    } else {
        entry.description = Some(text.to_owned());
    }
    Ok(())
}

fn strip_keyword<'a>(input: &'a str, keyword: &str) -> Option<&'a str> {
    input
        .get(..keyword.len())
        .filter(|prefix| prefix.eq_ignore_ascii_case(keyword))
        .and_then(|_| input.get(keyword.len()..))
}

fn require_space(input: &str, line: usize) -> Result<&str, ParseError> {
    if !input.starts_with(char::is_whitespace) {
        return Err(ParseError {
            line,
            message: "expected a space between fields".into(),
        });
    }
    let remaining = input.trim_start_matches(char::is_whitespace);
    if remaining.is_empty() {
        return Err(ParseError {
            line,
            message: "expected another field".into(),
        });
    }
    Ok(remaining)
}

fn parse_quoted(input: &str, line: usize) -> Result<(String, &str), ParseError> {
    let quoted = input.strip_prefix('"').ok_or_else(|| ParseError {
        line,
        message: "expected quoted text".into(),
    })?;
    let mut text = String::new();
    // Byte offsets from char_indices keep the remaining slice valid for Unicode text.
    let mut characters = quoted.char_indices();
    while let Some((position, character)) = characters.next() {
        match character {
            '"' => return Ok((text, &quoted[position + 1..])),
            '\\' => match characters.next() {
                Some((_, '"')) => text.push('"'),
                Some((_, '\\')) => text.push('\\'),
                _ => {
                    return Err(ParseError {
                        line,
                        message: "invalid quoted-text escape".into(),
                    });
                }
            },
            _ => text.push(character),
        }
    }
    Err(ParseError {
        line,
        message: "unterminated quoted text".into(),
    })
}
