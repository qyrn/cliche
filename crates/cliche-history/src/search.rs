use gtk::glib::{self, NormalizeMode};

fn is_combining_mark(character: char) -> bool {
    matches!(character, '\u{0300}'..='\u{036F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}')
}

pub fn searchable_text(text: &str) -> String {
    let decomposed = glib::normalize(text, NormalizeMode::All);
    let lowered: String = decomposed
        .chars()
        .filter(|character| !is_combining_mark(*character))
        .flat_map(char::to_lowercase)
        .collect();
    lowered.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn search_words(query: &str) -> Vec<String> {
    searchable_text(query)
        .split(' ')
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn contains_all_words(text: &str, words: &[String]) -> bool {
    if words.is_empty() {
        return true;
    }
    let haystack = searchable_text(text);
    words.iter().all(|word| haystack.contains(word.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_accents_case_and_spacing() {
        assert_eq!(searchable_text("  Été\n à  PARIS "), "ete a paris");
        assert_eq!(search_words("Café  crème"), ["cafe", "creme"]);
        assert!(search_words("   ").is_empty());
    }

    #[test]
    fn every_word_must_appear_somewhere() {
        let words = search_words("facture edf");
        assert!(contains_all_words("Votre Facture\nEDF de décembre", &words));
        assert!(!contains_all_words("Votre facture", &words));
        assert!(contains_all_words("anything", &[]));
    }
}
