//! Surveys this browser sent answers to, so one that warns before a second response can.
//! Kept in localStorage under `tmq:answered`: link keys joined by spaces, newest last.
//! Browser only: call from events and effects.

use crate::ui::draft::storage;

const KEY: &str = "tmq:answered";
/// Oldest keys drop off past this.
const MAX_KEYS: usize = 200;

pub fn contains(survey: &str) -> bool {
    read().split(' ').any(|k| k == survey)
}

pub fn remember(survey: &str) {
    let Some(storage) = storage() else { return };
    _ = storage.set_item(KEY, &add(&read(), survey));
}

fn read() -> String {
    storage()
        .and_then(|s| s.get_item(KEY).ok().flatten())
        .unwrap_or_default()
}

/// `keys` with `survey` moved or added to the end, capped at `MAX_KEYS`.
fn add(keys: &str, survey: &str) -> String {
    let mut keys: Vec<&str> = keys
        .split(' ')
        .filter(|k| !k.is_empty() && *k != survey)
        .collect();
    keys.push(survey);
    let skip = keys.len().saturating_sub(MAX_KEYS);
    keys[skip..].join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_moves_repeat_to_end() {
        assert_eq!(add("a b c", "a"), "b c a");
        assert_eq!(add("", "a"), "a");
    }

    #[test]
    fn add_drops_oldest_past_cap() {
        let keys: Vec<String> = (1..=MAX_KEYS).map(|n| n.to_string()).collect();
        let value = add(&keys.join(" "), "z");
        let kept: Vec<&str> = value.split(' ').collect();
        assert_eq!(kept.len(), MAX_KEYS);
        assert_eq!(kept.first(), Some(&"2"));
        assert_eq!(kept.last(), Some(&"z"));
    }
}
