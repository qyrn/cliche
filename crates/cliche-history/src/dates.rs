use cliche_shared::texts::Texts;
use gtk::glib::DateTime;

pub type DayKey = (i32, i32, i32);

fn local_time(taken_at: f64) -> Option<DateTime> {
    DateTime::from_unix_local((taken_at / 1000.0).floor() as i64).ok()
}

fn key_of(date: &DateTime) -> DayKey {
    let (year, month, day) = date.ymd();
    (year, month, day)
}

pub fn day_key(taken_at: f64) -> DayKey {
    local_time(taken_at)
        .map(|date| key_of(&date))
        .unwrap_or_default()
}

fn capitalized(text: &str) -> String {
    let mut characters = text.chars();
    characters
        .next()
        .map(|first| first.to_uppercase().chain(characters).collect())
        .unwrap_or_default()
}

pub fn day_label(taken_at: f64, texts: &Texts) -> String {
    let (Some(date), Ok(now)) = (local_time(taken_at), DateTime::now_local()) else {
        return String::new();
    };
    let day = key_of(&date);
    if day == key_of(&now) {
        return texts.today.to_owned();
    }
    if now
        .add_days(-1)
        .is_ok_and(|yesterday| key_of(&yesterday) == day)
    {
        return texts.yesterday.to_owned();
    }
    let pattern = if date.year() == now.year() {
        "%A %-d %B"
    } else {
        "%-d %B %Y"
    };
    date.format(pattern)
        .map(|label| capitalized(&label))
        .unwrap_or_default()
}

pub fn time_label(taken_at: f64) -> String {
    local_time(taken_at)
        .and_then(|date| date.format("%H:%M").ok())
        .map(String::from)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cliche_shared::texts::texts;

    #[test]
    fn recent_days_get_a_word_instead_of_a_date() {
        let now = DateTime::now_local().unwrap();
        let milliseconds = |date: &DateTime| date.to_unix() as f64 * 1000.0;
        assert_eq!(day_label(milliseconds(&now), texts()), texts().today);
        assert_eq!(
            day_label(milliseconds(&now.add_days(-1).unwrap()), texts()),
            texts().yesterday
        );
        let long_ago = now.add_years(-2).unwrap();
        assert!(
            day_label(milliseconds(&long_ago), texts()).ends_with(&long_ago.year().to_string())
        );
    }

    #[test]
    fn capitalizes_the_first_letter_only() {
        assert_eq!(capitalized("lundi 3 mars"), "Lundi 3 mars");
        assert_eq!(capitalized(""), "");
    }
}
