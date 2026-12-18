use ingle_core::badge::{read_title, Mark};

#[test]
fn reads_a_count_at_the_start() {
    assert_eq!(read_title("(3) WhatsApp", false), Mark::Count(3));
    assert_eq!(read_title("  (99+) Chat", false), Mark::Count(99));
}

#[test]
fn ignores_a_count_elsewhere_unless_asked() {
    let gmail = "Inbox (12) - me@example.com - Gmail";
    assert_eq!(read_title(gmail, false), Mark::Nothing);
    assert_eq!(read_title(gmail, true), Mark::Count(12));
    assert_eq!(read_title("Plan (draft) (7)", true), Mark::Count(7));
}

#[test]
fn does_not_take_years_or_zero_for_counts() {
    assert_eq!(read_title("(2024) Report", false), Mark::Nothing);
    assert_eq!(read_title("(0) Inbox", false), Mark::Nothing);
    assert_eq!(read_title("() x", true), Mark::Nothing);
}

#[test]
fn reads_a_dot() {
    assert_eq!(read_title("• Discord | general", false), Mark::Dot);
    assert_eq!(read_title("* general - Acme - Slack", false), Mark::Dot);
    assert_eq!(read_title("! general - Acme - Slack", false), Mark::Dot);
    assert_eq!(read_title("*bold* text", false), Mark::Nothing);
    assert_eq!(read_title("", false), Mark::Nothing);
}
