use std::sync::LazyLock;

use cliche_shared::geometry::Region;
use cliche_shared::ocr::RecognizedWord;
use regex::Regex;

const MIXED_SECRET_LENGTH: usize = 32;

static PERSONAL_INFO_PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"(?i)[\w.%+-]+@[\w-]+(?:\.[\w-]+)*\.[a-z]{2,}",
        r"(?:\+33\s?|\b0)[1-9](?:[\s.-]?\d{2}){4}\b",
        r"\+\d{1,3}(?:[\s.-]?\d{2,4}){3,5}\b",
        r"\b[A-Z]{2}\d{2}(?:\s?[A-Z0-9]{4}){3,7}(?:\s?[A-Z0-9]{1,3})?\b",
        r"\b\d{4}(?:[\s-]?\d{4}){3}\b",
        r"\b(?:sk|pk|rk)-[\w-]{16,}|\bgh[pousr]_[A-Za-z0-9]{20,}|\bgithub_pat_\w{20,}|\bglpat-[\w-]{20,}|\bxox[abprs]-[\w-]{10,}|\bAKIA[0-9A-Z]{16}\b|\bAIza[\w-]{30,}",
        r"\beyJ[\w-]{10,}\.[\w-]{10,}\.[\w-]{10,}",
    ]
    .iter()
    .filter_map(|pattern| Regex::new(pattern).ok())
    .collect()
});

static SECRET_CANDIDATE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\b[\w-]{32,}").ok());

struct WordSpan {
    start: usize,
    end: usize,
    bounds: Region,
}

fn grouped_by_line(words: &[RecognizedWord]) -> Vec<Vec<&RecognizedWord>> {
    let mut lines: Vec<Vec<&RecognizedWord>> = Vec::new();
    for word in words {
        match lines.iter_mut().find(|line| line[0].line == word.line) {
            Some(line) => line.push(word),
            None => lines.push(vec![word]),
        }
    }
    lines
}

fn spans_of(line: &[&RecognizedWord]) -> (String, Vec<WordSpan>) {
    let mut text = String::new();
    let mut spans = Vec::new();
    for word in line {
        if !text.is_empty() {
            text.push(' ');
        }
        spans.push(WordSpan {
            start: text.len(),
            end: text.len() + word.text.len(),
            bounds: word.bounds,
        });
        text.push_str(&word.text);
    }
    (text, spans)
}

fn union_of(boxes: impl Iterator<Item = Region>) -> Option<Region> {
    boxes.reduce(|first, second| {
        let left = first.x.min(second.x);
        let top = first.y.min(second.y);
        let right = first.right().max(second.right());
        let bottom = first.bottom().max(second.bottom());
        Region {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        }
    })
}

fn is_mixed_secret(candidate: &str) -> bool {
    candidate.len() >= MIXED_SECRET_LENGTH
        && candidate
            .chars()
            .any(|character| character.is_ascii_lowercase())
        && candidate
            .chars()
            .any(|character| character.is_ascii_uppercase())
        && candidate
            .chars()
            .any(|character| character.is_ascii_digit())
}

fn sensitive_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = PERSONAL_INFO_PATTERNS
        .iter()
        .flat_map(|pattern| {
            pattern
                .find_iter(text)
                .map(|found| (found.start(), found.end()))
        })
        .collect();
    if let Some(candidates) = SECRET_CANDIDATE.as_ref() {
        ranges.extend(
            candidates
                .find_iter(text)
                .filter(|found| is_mixed_secret(found.as_str()))
                .map(|found| (found.start(), found.end())),
        );
    }
    ranges
}

fn sensitive_boxes_in(line: &[&RecognizedWord]) -> Vec<Region> {
    let (text, spans) = spans_of(line);
    sensitive_ranges(&text)
        .into_iter()
        .filter_map(|(start, end)| {
            union_of(
                spans
                    .iter()
                    .filter(|span| span.start < end && span.end > start)
                    .map(|span| span.bounds),
            )
        })
        .collect()
}

fn padded_within(bounds: Region, zone: Region) -> Option<Region> {
    let padding = 2.max((f64::from(bounds.height) * 0.25).round() as i32);
    let left = zone.x.max(zone.x + bounds.x - padding);
    let top = zone.y.max(zone.y + bounds.y - padding);
    let right = zone.right().min(zone.x + bounds.right() + padding);
    let bottom = zone.bottom().min(zone.y + bounds.bottom() + padding);
    (right > left && bottom > top).then_some(Region {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

fn is_covered_by_another(area: &Region, index: usize, areas: &[Region]) -> bool {
    areas.iter().enumerate().any(|(other_index, other)| {
        if other_index == index || !other.contains(area) {
            return false;
        }
        !area.contains(other) || other_index < index
    })
}

pub fn personal_info_areas(words: &[RecognizedWord], zone: Region) -> Vec<Region> {
    let areas: Vec<Region> = grouped_by_line(words)
        .iter()
        .flat_map(|line| sensitive_boxes_in(line))
        .filter_map(|bounds| padded_within(bounds, zone))
        .collect();
    areas
        .iter()
        .enumerate()
        .filter(|(index, area)| !is_covered_by_another(area, *index, &areas))
        .map(|(_, area)| *area)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, line: &str, x: i32) -> RecognizedWord {
        RecognizedWord {
            text: text.to_owned(),
            line: line.to_owned(),
            bounds: Region {
                x,
                y: 10,
                width: 40,
                height: 20,
            },
        }
    }

    const ZONE: Region = Region {
        x: 100,
        y: 100,
        width: 1000,
        height: 500,
    };

    #[test]
    fn finds_an_email_and_pads_it_inside_the_zone() {
        let words = [word("écris", "1", 0), word("moi@exemple.fr", "1", 50)];
        assert_eq!(
            personal_info_areas(&words, ZONE),
            vec![Region {
                x: 145,
                y: 105,
                width: 50,
                height: 30
            }]
        );
    }

    #[test]
    fn joins_a_phone_number_split_across_words() {
        let words = [
            word("06", "1", 0),
            word("12", "1", 50),
            word("34", "1", 100),
            word("56", "1", 150),
            word("78", "1", 200),
        ];
        assert_eq!(
            personal_info_areas(&words, ZONE),
            vec![Region {
                x: 100,
                y: 105,
                width: 245,
                height: 30
            }]
        );
    }

    #[test]
    fn spots_mixed_secrets_but_not_plain_words() {
        assert!(is_mixed_secret("aB3dEfGhIjKlMnOpQrStUvWxYz012345"));
        assert!(!is_mixed_secret("abcdefghijklmnopqrstuvwxyzabcdef"));
    }

    #[test]
    fn keeps_one_area_when_patterns_overlap() {
        let words = [word("+33612345678", "1", 0)];
        assert_eq!(personal_info_areas(&words, ZONE).len(), 1);
    }
}
