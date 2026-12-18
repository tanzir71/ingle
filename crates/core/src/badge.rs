//! Reads an unread mark from a page title.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Nothing,
    Dot,
    Count(u32),
}

fn count_at_start(text: &str) -> Option<u32> {
    let rest = text.strip_prefix('(')?;
    let end = rest.find(')')?;
    let mut digits = &rest[..end];
    if let Some(stripped) = digits.strip_suffix('+') {
        digits = stripped;
    }
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u32 = digits.parse().ok()?;
    if (1..=999).contains(&n) {
        Some(n)
    } else {
        None
    }
}

pub fn read_title(title: &str, anywhere: bool) -> Mark {
    let text = title.trim_start();
    if let Some(n) = count_at_start(text) {
        return Mark::Count(n);
    }
    if anywhere {
        for (i, ch) in text.char_indices() {
            if ch == '(' {
                if let Some(n) = count_at_start(&text[i..]) {
                    return Mark::Count(n);
                }
            }
        }
    }
    let mut chars = text.chars();
    match chars.next() {
        Some('•') | Some('●') => Mark::Dot,
        Some('*') | Some('!') => {
            if chars.next() == Some(' ') {
                Mark::Dot
            } else {
                Mark::Nothing
            }
        }
        _ => Mark::Nothing,
    }
}
