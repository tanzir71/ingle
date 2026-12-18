use ingle_core::contracts::engine::Rect;
use ingle_core::layout::{page_rect, Frame};

const F: Frame = Frame { window_w: 1280.0, window_h: 768.0, rail: false, panel: false, strip: false, command: 0.0 };

fn r(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

#[test]
fn plain_window() {
    assert_eq!(page_rect(&F), r(208.0, 40.0, 1072.0, 728.0));
}

#[test]
fn rail_and_panel_change_the_width() {
    assert_eq!(page_rect(&Frame { rail: true, ..F }), r(48.0, 40.0, 1232.0, 728.0));
    assert_eq!(page_rect(&Frame { panel: true, ..F }), r(208.0, 40.0, 776.0, 728.0));
}

#[test]
fn strip_takes_height() {
    assert_eq!(page_rect(&Frame { strip: true, ..F }), r(208.0, 76.0, 1072.0, 692.0));
}

#[test]
fn command_list_slides_the_page_without_resizing_it() {
    assert_eq!(page_rect(&Frame { command: 172.0, ..F }), r(208.0, 212.0, 1072.0, 728.0));
}

#[test]
fn tiny_window_never_gives_a_negative_size() {
    let tiny = Frame { window_w: 100.0, window_h: 20.0, panel: true, ..F };
    assert_eq!(page_rect(&tiny), r(208.0, 40.0, 1.0, 1.0));
}
