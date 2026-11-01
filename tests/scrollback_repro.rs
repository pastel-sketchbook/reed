//! Scrollback regression tests for the viewer's VT setup.
//!
//! `viewer::run` must configure the VT so that a document taller than the
//! screen is **fully** reachable by scrolling up:
//!
//! 1. After `Terminal::new`, libghostty-vt enforces a default 10 KiB
//!    scrollback *byte* cap (`max_scrollback_bytes = 10_000`) in addition to
//!    any line cap. With that cap, history pages are pruned and a long
//!    document can only be scrolled up partway (see
//!    `store_at_default_bytes`).
//! 2. `viewer.rs` therefore removes the byte cap via
//!    `set_scrollback_max_bytes(None)`; memory stays bounded by the
//!    configured line limit (`--max-scrollback`).
//!
//! Test 1 mirrors exactly the configuration `viewer.rs` applies; if the
//! viewer ever opens documents that cannot be scrolled to the top again,
//! check that `set_scrollback_max_bytes(None)` is still called there.

use libghostty_vt::Terminal;
use libghostty_vt::terminal::ScrollViewport;

const COLS: u16 = 80;
const ROWS: u16 = 10; // small visible area: most of the doc lands in scrollback
const DOC_LINES: usize = 3_000;
/// Expected scrollable total after feeding the document: one row per line
/// plus the final active row.
const DOC_TOTAL: u64 = DOC_LINES as u64 + 1;

/// Feed a `DOC_LINES`-row document into the terminal, applying the same
/// limits `viewer::run` applies. Returns the terminal.
fn build_viewer_like() -> anyhow::Result<Terminal<'static, 'static>> {
    let mut term = Terminal::new(COLS, ROWS)?;
    // Same configuration as viewer.rs:
    term.set_scrollback_max_lines(Some(300_000))
        .expect("set line limit");
    term.set_scrollback_max_bytes(None)
        .expect("remove byte limit");

    let mut text = String::with_capacity(DOC_LINES * 8);
    for i in 0..DOC_LINES {
        use std::fmt::Write as _;
        let _ = write!(text, "L{i:04}\r\n");
    }
    term.vt_write(text.as_bytes());
    Ok(term)
}

#[test]
fn full_document_scrollable_after_open() -> anyhow::Result<()> {
    let mut term = build_viewer_like()?;

    // The VT pins the viewport to the bottom after vt_write (this is what
    // made documents open at the end; viewer.rs scrolls to Top itself).
    let sb = term.scrollbar()?;
    assert_eq!(
        sb.offset + sb.len,
        sb.total,
        "viewport starts at the bottom"
    );

    // The entire document must be retained in the scrollable area.
    assert_eq!(sb.total, DOC_TOTAL, "all history retained");

    // One-row scroll-ups (the j / arrow / mouse-wheel path) must be able to
    // walk all the way back to the top of the document.
    let mut steps = 0usize;
    loop {
        term.scroll_viewport(ScrollViewport::Delta(-1));
        steps += 1;
        if term.scrollbar()?.offset == 0 || steps > DOC_LINES + 5 {
            break;
        }
    }
    let sb = term.scrollbar()?;
    assert_eq!(sb.offset, 0, "delta scrolling must reach the top");
    assert_eq!(sb.total, DOC_TOTAL, "document not trimmed while scrolling");
    Ok(())
}

#[test]
fn store_at_default_bytes() -> anyhow::Result<()> {
    // Documents the defect: with only the line limit set, the library's
    // 10 KiB byte cap prunes history long before 3 000 rows.
    let mut term = Terminal::new(COLS, ROWS)?;
    term.set_scrollback_max_lines(Some(300_000))
        .expect("set line limit");
    let mut text = String::with_capacity(DOC_LINES * 8);
    for i in 0..DOC_LINES {
        use std::fmt::Write as _;
        let _ = write!(text, "L{i:04}\r\n");
    }
    term.vt_write(text.as_bytes());

    let sb = term.scrollbar()?;
    assert!(
        sb.total < DOC_TOTAL,
        "expected the 10 KiB byte cap to trim history (total={})",
        sb.total
    );
    Ok(())
}
