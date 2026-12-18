use ingle_core::badge::Mark;
use ingle_core::report::{parse, Report, MAX_BODY, MAX_NOTES, MAX_TITLE};

#[test]
fn reads_badge_and_notes() {
    let r = parse(r#"{"badge":4,"notes":[{"title":"Mira","body":"Hello"}]}"#);
    assert_eq!(r.badge, Some(Mark::Count(4)));
    assert_eq!((r.notes[0].title.as_str(), r.notes[0].body.as_str()), ("Mira", "Hello"));
    assert_eq!(parse(r#"{"badge":0}"#).badge, Some(Mark::Nothing));
    assert_eq!(parse(r#"{"badge":"dot"}"#).badge, Some(Mark::Dot));
    assert_eq!(parse(r#"{"badge":null}"#).badge, None);
}

#[test]
fn reads_json_inside_a_json_string() {
    assert_eq!(parse(r#""{\"badge\":2}""#).badge, Some(Mark::Count(2)));
}

#[test]
fn broken_input_gives_an_empty_report() {
    for bad in ["", "null", "[]", "{", r#"{"notes":"x"}"#, r#"{"badge":-1}"#] {
        assert_eq!(parse(bad), Report::default(), "{bad}");
    }
}

#[test]
fn limits_what_a_page_can_send() {
    let long = "x".repeat(1000);
    let note = format!(r#"{{"title":"{long}","body":"{long}"}}"#);
    let many = vec![note; 20].join(",");
    let r = parse(&format!(r#"{{"badge":123456,"notes":[{many}]}}"#));
    assert_eq!(r.badge, Some(Mark::Count(999)));
    assert_eq!(r.notes.len(), MAX_NOTES);
    assert_eq!(r.notes[0].title.len(), MAX_TITLE);
    assert_eq!(r.notes[0].body.len(), MAX_BODY);
    let odd = parse(r#"{"notes":[{"title":"a\nb","body":"c\u0007"},{"title":"  "},{"body":"x"}]}"#);
    assert_eq!(odd.notes.len(), 1);
    assert_eq!((odd.notes[0].title.as_str(), odd.notes[0].body.as_str()), ("a b", "c"));
}
