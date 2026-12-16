//! The input schedule both emulators get: untouched attract mode, then coin, start and play.

/// A button held from `start` (inclusive) to `end` (exclusive), in frames.
#[derive(Clone, Debug)]
pub struct Span {
    pub start: i64,
    pub end: i64,
    pub buttons: Vec<&'static str>,
}

/// `attract` frames untouched, then coin twice, start, a button, a second start and confirm
/// (for games with a select screen), then directions and buttons in turn to `total`.
pub fn build(total: i64, attract: i64) -> Vec<Span> {
    let s = |start: i64, end: i64, b: &[&'static str]| Span { start, end, buttons: b.to_vec() };
    let mut spans = vec![
        s(attract, attract + 8, &["coin"]),
        s(attract + 30, attract + 38, &["coin"]),
        s(attract + 60, attract + 68, &["start"]),
        s(attract + 90, attract + 98, &["btn1"]),
        s(attract + 150, attract + 158, &["start"]),
        s(attract + 190, attract + 198, &["btn1"]),
        s(attract + 230, attract + 238, &["btn1"]),
    ];
    let dirs = ["right", "left", "up", "down"];
    let mut f = attract + 260;
    let mut step = 0;
    while f < total {
        spans.push(s(f, (f + 30).min(total), &[dirs[step % 4]]));
        if f + 6 < total {
            spans.push(s(f + 6, (f + 14).min(total), &["btn1"]));
        }
        if f + 18 < total {
            spans.push(s(f + 18, (f + 24).min(total), &["btn2"]));
        }
        f += 30;
        step += 1;
    }
    spans
}

/// The schedule moved by `offset` frames (spans that end before frame 0 are dropped).
pub fn shift(spans: &[Span], offset: i64) -> Vec<Span> {
    spans
        .iter()
        .filter(|sp| sp.end + offset > 0)
        .map(|sp| Span {
            start: (sp.start + offset).max(0),
            end: (sp.end + offset).max(0),
            buttons: sp.buttons.clone(),
        })
        .collect()
}

/// MAME's input token for a button name.
pub fn mame_token(name: &str) -> &'static str {
    match name {
        "coin" => "COIN1",
        "start" => "START1",
        "up" => "P1_JOYSTICK_UP",
        "down" => "P1_JOYSTICK_DOWN",
        "left" => "P1_JOYSTICK_LEFT",
        "right" => "P1_JOYSTICK_RIGHT",
        "btn1" => "P1_BUTTON1",
        "btn2" => "P1_BUTTON2",
        _ => "P1_BUTTON3",
    }
}

/// cabemu's player 1 bits for the buttons held at `frame`.
pub fn bits_at(spans: &[Span], frame: i64) -> u32 {
    let mut bits = 0;
    for sp in spans {
        if frame >= sp.start && frame < sp.end {
            for b in &sp.buttons {
                bits |= match *b {
                    "up" => 1 << 0,
                    "down" => 1 << 1,
                    "left" => 1 << 2,
                    "right" => 1 << 3,
                    "btn1" => 1 << 4,
                    "btn2" => 1 << 5,
                    "btn3" => 1 << 6,
                    "start" => 1 << 10,
                    "coin" => 1 << 11,
                    _ => 0,
                };
            }
        }
    }
    bits
}
