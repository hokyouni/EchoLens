use crate::types::CaptionItem;

const MAX_ITEMS: usize = 1000;
const MAX_TEXT_LENGTH: usize = 10000; // 10KB per field to prevent memory exhaustion

pub struct CaptionLog {
    pub items: Vec<CaptionItem>,
}

impl CaptionLog {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn update(&mut self, mut item: CaptionItem) {
        // Truncate text fields if too long to prevent memory exhaustion
        if item.text.len() > MAX_TEXT_LENGTH {
            item.text.truncate(MAX_TEXT_LENGTH);
        }
        if item.translation.len() > MAX_TEXT_LENGTH {
            item.translation.truncate(MAX_TEXT_LENGTH);
        }

        if let Some(pos) = self
            .items
            .iter()
            .rposition(|existing| existing.sentence_id == item.sentence_id)
        {
            self.items[pos] = item;
        } else {
            self.items.push(item);
            // Prune oldest entries if we exceed the limit
            if self.items.len() > MAX_ITEMS {
                let excess = self.items.len() - MAX_ITEMS;
                self.items.drain(0..excess);
            }
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: u32, text: &str, done: bool) -> CaptionItem {
        CaptionItem {
            sentence_id: id,
            text: text.into(),
            translation: "".into(),
            begin_time: 0,
            end_time: 0,
            sentence_end: done,
        }
    }

    #[test]
    fn partial_updates_in_place() {
        let mut log = CaptionLog::new();
        log.update(item(1, "hel", false));
        log.update(item(1, "hello", false));
        log.update(item(1, "hello world", true));
        assert_eq!(log.items.len(), 1);
        assert_eq!(log.items[0].text, "hello world");
        assert!(log.items[0].sentence_end);
    }

    #[test]
    fn new_sentence_appends() {
        let mut log = CaptionLog::new();
        log.update(item(1, "first", true));
        log.update(item(2, "second", false));
        assert_eq!(log.items.len(), 2);
    }

    #[test]
    fn clear_empties_log() {
        let mut log = CaptionLog::new();
        log.update(item(1, "x", true));
        log.clear();
        assert!(log.items.is_empty());
    }

    #[test]
    fn prunes_oldest_when_exceeds_max_items() {
        let mut log = CaptionLog::new();
        // Add MAX_ITEMS + 10 items
        for i in 0..(MAX_ITEMS + 10) {
            log.update(item(i as u32, &format!("text {}", i), true));
        }
        // Should be capped at MAX_ITEMS
        assert_eq!(log.items.len(), MAX_ITEMS);
        // Oldest entries should be removed, so we should have items 10..1010
        assert_eq!(log.items[0].sentence_id, 10);
        assert_eq!(
            log.items.last().unwrap().sentence_id,
            (MAX_ITEMS + 9) as u32
        );
    }

    #[test]
    fn update_in_place_does_not_trigger_pruning() {
        let mut log = CaptionLog::new();
        // Add MAX_ITEMS items
        for i in 0..MAX_ITEMS {
            log.update(item(i as u32, &format!("text {}", i), false));
        }
        assert_eq!(log.items.len(), MAX_ITEMS);
        // Update an existing item should not change size
        log.update(item(0, "updated", true));
        assert_eq!(log.items.len(), MAX_ITEMS);
        assert_eq!(log.items[0].text, "updated");
    }

    #[test]
    fn truncates_text_exceeding_max_length() {
        let mut log = CaptionLog::new();
        let long_text = "x".repeat(MAX_TEXT_LENGTH + 5000);
        let long_translation = "y".repeat(MAX_TEXT_LENGTH + 3000);

        let item = CaptionItem {
            sentence_id: 1,
            text: long_text.clone(),
            translation: long_translation.clone(),
            begin_time: 0,
            end_time: 0,
            sentence_end: true,
        };

        log.update(item);

        assert_eq!(log.items.len(), 1);
        assert_eq!(log.items[0].text.len(), MAX_TEXT_LENGTH);
        assert_eq!(log.items[0].translation.len(), MAX_TEXT_LENGTH);
        // Verify truncation preserved the beginning of the text
        assert!(log.items[0].text.starts_with('x'));
        assert!(log.items[0].translation.starts_with('y'));
    }
}
