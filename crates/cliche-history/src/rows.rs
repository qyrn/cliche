use std::rc::Rc;

use crate::captures::CaptureEntry;
use crate::dates::{DayKey, day_key};

#[derive(Debug, PartialEq)]
pub enum Row {
    Day(f64),
    Frames(Vec<Rc<CaptureEntry>>),
}

pub fn rows_of(
    entries: &[Rc<CaptureEntry>],
    columns: usize,
    key_of: impl Fn(f64) -> DayKey,
) -> Vec<Row> {
    let columns = columns.max(1);
    let mut rows = Vec::new();
    let mut start = 0;
    while start < entries.len() {
        let day = key_of(entries[start].taken_at);
        let length = entries[start..]
            .iter()
            .take_while(|entry| key_of(entry.taken_at) == day)
            .count();
        rows.push(Row::Day(entries[start].taken_at));
        rows.extend(
            entries[start..start + length]
                .chunks(columns)
                .map(|chunk| Row::Frames(chunk.to_vec())),
        );
        start += length;
    }
    rows
}

pub fn rows_by_local_day(entries: &[Rc<CaptureEntry>], columns: usize) -> Vec<Row> {
    rows_of(entries, columns, day_key)
}

pub fn columns_for(width: i32, minimum_cell: i32, gap: i32) -> usize {
    ((width + gap) / (minimum_cell + gap)).max(1) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn entry(taken_at: f64) -> Rc<CaptureEntry> {
        Rc::new(CaptureEntry {
            name: taken_at.to_string(),
            path: PathBuf::new(),
            taken_at,
        })
    }

    #[test]
    fn splits_days_into_rows_of_columns() {
        let entries: Vec<_> = [25.0, 24.0, 23.0, 12.0].into_iter().map(entry).collect();
        let rows = rows_of(&entries, 2, |taken_at| (0, 0, (taken_at / 10.0) as i32));
        let shape: Vec<String> = rows
            .iter()
            .map(|row| match row {
                Row::Day(taken_at) => format!("day {taken_at}"),
                Row::Frames(frames) => format!("{} frames", frames.len()),
            })
            .collect();
        assert_eq!(
            shape,
            ["day 25", "2 frames", "1 frames", "day 12", "1 frames"]
        );
    }

    #[test]
    fn fits_as_many_columns_as_the_width_allows() {
        assert_eq!(columns_for(1024, 210, 14), 4);
        assert_eq!(columns_for(100, 210, 14), 1);
    }
}
