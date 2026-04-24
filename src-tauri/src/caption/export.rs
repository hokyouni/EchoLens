use crate::types::CaptionItem;

fn ms_to_srt(ms: u64) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1_000;
    let millis = ms % 1_000;
    format!("{:02}:{:02}:{:02},{:03}", h, m, s, millis)
}

pub fn to_srt(items: &[CaptionItem]) -> String {
    items
        .iter()
        .filter(|item| item.sentence_end)
        .enumerate()
        .map(|(idx, item)| {
            let text = item.text.replace('\n', " ");
            if !item.translation.is_empty() {
                format!(
                    "{}\n{} --> {}\n{}\n{}\n\n",
                    idx + 1,
                    ms_to_srt(item.begin_time),
                    ms_to_srt(item.end_time),
                    text,
                    item.translation.replace('\n', " "),
                )
            } else {
                format!(
                    "{}\n{} --> {}\n{}\n\n",
                    idx + 1,
                    ms_to_srt(item.begin_time),
                    ms_to_srt(item.end_time),
                    text,
                )
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CaptionItem;

    fn make_item(id: u32, text: &str, begin: u64, end: u64, done: bool) -> CaptionItem {
        CaptionItem {
            sentence_id: id,
            text: text.into(),
            translation: "".into(),
            begin_time: begin,
            end_time: end,
            sentence_end: done,
        }
    }

    #[test]
    fn ms_to_srt_formats_correctly() {
        assert_eq!(ms_to_srt(0), "00:00:00,000");
        assert_eq!(ms_to_srt(3_661_001), "01:01:01,001");
        assert_eq!(ms_to_srt(1_500), "00:00:01,500");
    }

    #[test]
    fn to_srt_skips_non_final() {
        let items = vec![
            make_item(1, "hello", 0, 1000, false),
            make_item(1, "hello world", 0, 1500, true),
        ];
        let srt = to_srt(&items);
        assert!(srt.contains("1\n"));
        assert!(srt.contains("hello world"));
        assert!(!srt.contains("hello\n"));
    }

    #[test]
    fn to_srt_multiple_items() {
        let items = vec![
            make_item(1, "first", 0, 1000, true),
            make_item(2, "second", 1000, 2000, true),
        ];
        let srt = to_srt(&items);
        assert!(srt.contains("1\n"));
        assert!(srt.contains("2\n"));
        assert!(srt.contains("first"));
        assert!(srt.contains("second"));
    }
}
