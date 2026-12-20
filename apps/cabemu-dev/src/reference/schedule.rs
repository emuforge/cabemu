//! The input schedule both emulators get: untouched attract mode, then coin, start and play;
//! or a script of the spans that `cabemu-dev run --inputs-json` reads.

/// What `player` (`0..=3`) holds from `start` (inclusive) to `end` (exclusive), in frames.
#[derive(Clone, Debug, Default)]
pub struct Span {
    pub start: i64,
    pub end: i64,
    pub player: usize,
    pub buttons: Vec<&'static str>,
    /// cabemu's sticks, as in `RawInput::axes`.
    pub axes: Option<[i16; 4]>,
    /// MAME's analog fields by input token: the port's value for a stick, wheel or pedal, the
    /// change each frame for a dial or trackball.
    pub mame: Vec<(String, i32)>,
    /// Buttons only cabemu gets, for a board that puts the cabinet's on other ones.
    pub pad: Vec<&'static str>,
    /// MAME's digital inputs by token, which only MAME gets.
    pub keys: Vec<String>,
}

/// The button names a script may use for both emulators.
const NAMES: [&str; 15] = [
    "up", "down", "left", "right", "btn1", "btn2", "btn3", "btn4", "btn5", "btn6", "start", "coin",
    "service", "l2", "r2",
];

/// `attract` frames untouched, then coin twice, start, a button, a second start and confirm
/// (for games with a select screen), then directions and buttons in turn to `total`.
pub fn build(total: i64, attract: i64) -> Vec<Span> {
    let s = |start: i64, end: i64, b: &[&'static str]| Span {
        start,
        end,
        player: 0,
        buttons: b.to_vec(),
        ..Span::default()
    };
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

/// Reads a script of spans `{"start": F, "end": F, "player": 1..4, "buttons": [...], "axes":
/// [...], "mame": {...}}` in the format of `cabemu-dev run --inputs-json`. `axes` and the triggers
/// (`l2`, `r2`) reach cabemu only, and `mame` gives MAME's analog fields, so a span with one of the
/// first two and no `mame` is refused, as is one with `pointer`.
pub fn read(path: &str) -> Result<Vec<Span>, String> {
    let bad = |why: String| format!("inputs json {path}: {why}");
    let text = std::fs::read_to_string(path).map_err(|e| bad(e.to_string()))?;
    let doc: serde_json::Value = serde_json::from_str(&text).map_err(|e| bad(e.to_string()))?;
    let list = doc.as_array().ok_or_else(|| bad("must be an array of span objects".into()))?;
    let mut spans = Vec::with_capacity(list.len());
    for span in list {
        let num = |key: &str| {
            span.get(key)
                .and_then(serde_json::Value::as_i64)
                .ok_or_else(|| bad(format!("missing integer \"{key}\"")))
        };
        if let Some(key) = ["pointer", "click"].iter().find(|k| span.get(**k).is_some()) {
            return Err(bad(format!("\"{key}\" is not fed to MAME; use \"axes\" and \"mame\"")));
        }
        let player = span.get("player").and_then(serde_json::Value::as_u64).unwrap_or(1);
        if !(1..=4).contains(&player) {
            return Err(bad(format!("player {player} is not 1 to 4")));
        }
        let buttons = names(span, "buttons").map_err(&bad)?;
        let pad = names(span, "cabemu_buttons").map_err(&bad)?;
        let mut keys = Vec::new();
        for key in
            span.get("mame_buttons").and_then(serde_json::Value::as_array).into_iter().flatten()
        {
            let key = key.as_str().filter(|k| token(k));
            keys.push(key.ok_or_else(|| bad("\"mame_buttons\" are MAME's tokens".into()))?.into());
        }
        let axes = match span.get("axes") {
            None => None,
            Some(a) => {
                let v: Vec<i64> = a
                    .as_array()
                    .map(|a| a.iter().filter_map(serde_json::Value::as_i64).collect())
                    .unwrap_or_default();
                let v: [i64; 4] =
                    v.try_into().map_err(|_| bad("\"axes\" needs four integers".into()))?;
                Some(v.map(|x| x.clamp(-32_767, 32_767) as i16))
            }
        };
        let mut mame = Vec::new();
        for (token, v) in
            span.get("mame").and_then(serde_json::Value::as_object).into_iter().flatten()
        {
            if !self::token(token) {
                return Err(bad(format!("{token} is not a MAME input token")));
            }
            let v = v.as_i64().and_then(|v| i32::try_from(v).ok());
            mame.push((token.clone(), v.ok_or_else(|| bad(format!("{token} needs an integer")))?));
        }
        if mame.is_empty() && (axes.is_some() || buttons.iter().any(|b| cabemu_only(b))) {
            return Err(bad(
                "\"axes\", l2 and r2 reach cabemu only: give MAME's fields in \"mame\"".into(),
            ));
        }
        let (start, end) = (num("start")?, num("end")?);
        spans.push(Span {
            start,
            end,
            player: player as usize - 1,
            buttons,
            axes,
            mame,
            pad,
            keys,
        });
    }
    Ok(spans)
}

fn token(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// The button names in `span`'s list `key`.
fn names(span: &serde_json::Value, key: &str) -> Result<Vec<&'static str>, String> {
    let mut out = Vec::new();
    for name in span.get(key).and_then(serde_json::Value::as_array).into_iter().flatten() {
        let name = name.as_str().ok_or("a button is not text")?;
        let lower = name.to_ascii_lowercase();
        let canon = match lower.as_str() {
            "b1" | "button1" => "btn1",
            "b2" | "button2" => "btn2",
            "b3" | "button3" => "btn3",
            "b4" | "button4" => "btn4",
            "b5" | "button5" => "btn5",
            "b6" | "button6" => "btn6",
            "start1" => "start",
            "coin1" => "coin",
            other => other,
        };
        let known = NAMES.iter().find(|n| **n == canon);
        out.push(*known.ok_or_else(|| format!("button {name} is not fed to MAME"))?);
    }
    Ok(out)
}

/// Whether a button is a trigger, which MAME has no digital input for.
pub fn cabemu_only(name: &str) -> bool {
    matches!(name, "l2" | "r2")
}

/// cabemu's sticks for each player at `frame`.
pub fn axes_at(spans: &[Span], frame: i64) -> [[i16; 4]; 4] {
    let mut out = [[0; 4]; 4];
    for sp in spans.iter().filter(|sp| (sp.start..sp.end).contains(&frame)) {
        if let Some(axes) = sp.axes {
            out[sp.player & 3] = axes;
        }
    }
    out
}

/// The schedule moved by `offset` frames (spans that end before frame 0 are dropped).
pub fn shift(spans: &[Span], offset: i64) -> Vec<Span> {
    spans
        .iter()
        .filter(|sp| sp.end + offset > 0)
        .map(|sp| Span {
            start: (sp.start + offset).max(0),
            end: (sp.end + offset).max(0),
            ..sp.clone()
        })
        .collect()
}

/// MAME's input token for player `player`'s (`0..=3`) button `name`.
pub fn mame_token(name: &str, player: usize) -> String {
    let p = player + 1;
    match name {
        "coin" => format!("COIN{p}"),
        "start" => format!("START{p}"),
        "service" => "SERVICE1".into(),
        "up" => format!("P{p}_JOYSTICK_UP"),
        "down" => format!("P{p}_JOYSTICK_DOWN"),
        "left" => format!("P{p}_JOYSTICK_LEFT"),
        "right" => format!("P{p}_JOYSTICK_RIGHT"),
        "btn1" => format!("P{p}_BUTTON1"),
        "btn2" => format!("P{p}_BUTTON2"),
        "btn4" => format!("P{p}_BUTTON4"),
        "btn5" => format!("P{p}_BUTTON5"),
        "btn6" => format!("P{p}_BUTTON6"),
        _ => format!("P{p}_BUTTON3"),
    }
}

/// cabemu's bits of each player for the buttons held at `frame`.
pub fn bits_at(spans: &[Span], frame: i64) -> [u32; 4] {
    let mut bits = [0; 4];
    for sp in spans {
        if frame >= sp.start && frame < sp.end {
            for b in sp.buttons.iter().chain(&sp.pad) {
                bits[sp.player & 3] |= match *b {
                    "up" => 1 << 0,
                    "down" => 1 << 1,
                    "left" => 1 << 2,
                    "right" => 1 << 3,
                    "btn1" => 1 << 4,
                    "btn2" => 1 << 5,
                    "btn3" => 1 << 6,
                    "btn4" => 1 << 7,
                    "btn5" => 1 << 8,
                    "btn6" => 1 << 9,
                    "start" => 1 << 10,
                    "coin" => 1 << 11,
                    "service" => 1 << 12,
                    "l2" => 1 << 13,
                    "r2" => 1 << 14,
                    _ => 0,
                };
            }
        }
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_feeds_each_player_by_mame_token_and_by_cabemu_bit_and_stick() {
        let dir = std::env::temp_dir().join(format!("cabemu-schedule-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("in.json");
        let text = r#"[{"start": 2, "end": 4, "buttons": ["coin", "B2"]},
                       {"start": 3, "end": 5, "player": 2, "buttons": ["left", "start"]}]"#;
        std::fs::write(&path, text).unwrap();
        let spans = read(path.to_str().unwrap()).unwrap();
        assert_eq!(bits_at(&spans, 1), [0; 4]);
        assert_eq!(bits_at(&spans, 3), [(1 << 11) | (1 << 5), (1 << 2) | (1 << 10), 0, 0]);
        assert_eq!(mame_token(spans[0].buttons[1], 0), "P1_BUTTON2");
        assert_eq!(mame_token(spans[1].buttons[1], 1), "START2");
        std::fs::write(&path, r#"[{"start": 0, "end": 1, "buttons": ["r2"]}]"#).unwrap();
        assert!(read(path.to_str().unwrap()).is_err());
        let text = r#"[{"start": 0, "end": 2, "player": 2, "buttons": ["r2"],
                        "axes": [-40000, 0, 0, 5], "mame": {"P2_PEDAL": 200, "P2_DIAL": -3}}]"#;
        std::fs::write(&path, text).unwrap();
        let spans = read(path.to_str().unwrap()).unwrap();
        assert_eq!(axes_at(&spans, 1), [[0; 4], [-32_767, 0, 0, 5], [0; 4], [0; 4]]);
        assert_eq!(axes_at(&spans, 2), [[0; 4]; 4]);
        assert_eq!(bits_at(&spans, 1)[1], 1 << 14);
        assert!(spans[0].mame.contains(&("P2_DIAL".into(), -3)));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
