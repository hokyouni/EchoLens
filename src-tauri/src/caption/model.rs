use crate::types::CaptionItem;

pub struct CaptionLog {
    pub items: Vec<CaptionItem>,
}

impl CaptionLog {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn update(&mut self, item: CaptionItem) {
        if let Some(pos) = self
            .items
            .iter()
            .rposition(|existing| existing.sentence_id == item.sentence_id)
        {
            self.items[pos] = item;
        } else {
            self.items.push(item);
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
}
