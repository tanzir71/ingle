//! The rectangle a web page gets. Numbers match the Figma variables `shell/*`.
use crate::contracts::engine::Rect;

pub const SIDEBAR: f64 = 208.0;
pub const RAIL: f64 = 48.0;
pub const TOP_BAR: f64 = 40.0;
pub const PANEL: f64 = 296.0;
pub const STRIP: f64 = 36.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub window_w: f64,
    pub window_h: f64,
    pub rail: bool,
    pub panel: bool,
    pub strip: bool,
    /// Height of the open command list, 0 when closed.
    pub command: f64,
}

pub fn page_rect(f: &Frame) -> Rect {
    let x = if f.rail { RAIL } else { SIDEBAR };
    let top = TOP_BAR + if f.strip { STRIP } else { 0.0 };
    let side = if f.panel { PANEL } else { 0.0 };
    let command = f.command.max(0.0);
    let y = top + command;
    let w = (f.window_w - x - side).max(1.0);
    let h = (f.window_h - top).max(1.0);
    Rect { x, y, w, h }
}
