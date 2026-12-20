//! `mame-listed MAME_SRC [--out FILE]`: writes `crates/cab-drivers/src/mame_listed.rs` from
//! MAME's drivers (`src/mame`). It has two tables:
//!
//! - **Revisions**: each clone MAME lists for a supported parent that is not a set here, when a
//!   supported set of the same game has the same ROM layout in MAME (the same regions and
//!   loads, at the same places and sizes) and the same machine and initialisation: it plays on
//!   that set's board with its own ROMs in place of the base's.
//! - **Listed CRC-32s**: for manifest entries without one, the CRC-32 MAME lists for that ROM.
//!
//! The counts of what was and was not taken, and why, go to standard error.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use cab_rom::{RomFlags, RomSetDesc};

use crate::DevErr;

/// One statement of a MAME `ROM_START` block.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Region {
        tag: String,
        size: String,
    },
    Rom {
        macro_name: String,
        name: String,
        offset: String,
        length: String,
        crc: Option<u32>,
        no_dump: bool,
    },
    Other(String),
}

/// One `GAME` line.
struct Game {
    name: String,
    parent: Option<String>,
    year: String,
    machine: String,
    init: String,
    manufacturer: String,
    description: String,
}

#[derive(Default)]
struct Mame {
    roms: HashMap<String, Vec<Token>>,
    games: Vec<Game>,
}

pub fn cmd(args: &[String]) -> Result<(), DevErr> {
    let usage = "mame-listed [--out FILE] MAME_SRC";
    let mut src = None;
    let mut out = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => out = Some(PathBuf::from(it.next().ok_or(usage)?)),
            other if !other.starts_with("--") => src = Some(PathBuf::from(other)),
            _ => return Err(usage.into()),
        }
    }
    let src = src.ok_or(usage)?;
    let src = if src.join("src/mame").is_dir() { src.join("src/mame") } else { src };
    let mame = read_mame(&src)?;
    let (text, report) = generate(&mame);
    eprintln!("{report}");
    match out {
        Some(path) => std::fs::write(&path, text)
            .map_err(|e| DevErr::Fatal(format!("cannot write {}: {e}", path.display())))?,
        None => print!("{text}"),
    }
    Ok(())
}

/// Whether `shortname` is in `apps/cabemu-lab/not-listed.tsv`: a set, or a parent whose clones, that
/// are not listed.
fn not_listed(shortname: &str) -> bool {
    include_str!("../../cabemu-lab/not-listed.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .any(|l| l.split('\t').next() == Some(shortname))
}

fn read_mame(dir: &Path) -> Result<Mame, DevErr> {
    let mut files = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        let read =
            std::fs::read_dir(&d).map_err(|e| format!("cannot read {}: {e}", d.display()))?;
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "cpp") {
                files.push(path);
            }
        }
    }
    files.sort();
    let mut mame = Mame::default();
    for file in files {
        let bytes =
            std::fs::read(&file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
        parse_file(&String::from_utf8_lossy(&bytes), &mut mame);
    }
    if mame.games.is_empty() {
        return Err(DevErr::Fatal(format!("no GAME lines under {}", dir.display())));
    }
    Ok(mame)
}

/// Source text without comments and preprocessor lines.
fn strip(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if c == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                out.push(c);
            }
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
                out.push('\n');
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
                out.push(' ');
            }
            _ => out.push(c),
        }
    }
    out.lines().filter(|l| !l.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n")
}

/// Splits `text` from `at` into macro calls: a name, and its arguments when it has any.
struct Calls<'t> {
    text: &'t str,
    at: usize,
}

impl<'t> Iterator for Calls<'t> {
    type Item = (&'t str, Option<&'t str>);

    fn next(&mut self) -> Option<Self::Item> {
        let bytes = self.text.as_bytes();
        let mut i = self.at;
        while i < bytes.len() {
            let c = bytes[i];
            if c == b'"' {
                i = skip_string(bytes, i);
            } else if c.is_ascii_alphabetic() || c == b'_' {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let name = &self.text[start..i];
                let mut j = i;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'(' {
                    let end = matching_paren(bytes, j);
                    self.at = end + 1;
                    return Some((name, Some(&self.text[j + 1..end])));
                }
                self.at = i;
                return Some((name, None));
            } else {
                i += 1;
            }
        }
        self.at = bytes.len();
        None
    }
}

fn skip_string(bytes: &[u8], at: usize) -> usize {
    let mut i = at + 1;
    while i < bytes.len() && bytes[i] != b'"' {
        i += if bytes[i] == b'\\' { 2 } else { 1 };
    }
    i + 1
}

fn matching_paren(bytes: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i = skip_string(bytes, i);
                continue;
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
        i += 1;
    }
    bytes.len().saturating_sub(1)
}

/// The arguments of a call, split at its own commas, trimmed.
fn arguments(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i = skip_string(bytes, i);
                continue;
            }
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                out.push(text[start..i].trim().to_owned());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(text[start..].trim().to_owned());
    out
}

/// The text of one or more adjacent C string literals.
fn literal(arg: &str) -> Option<String> {
    let arg = arg.trim();
    if !arg.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let bytes = arg.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let end = skip_string(bytes, i);
            let inner = &arg[i + 1..end - 1];
            let mut chars = inner.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    match chars.next() {
                        Some('"') => out.push('"'),
                        Some('\\') => out.push('\\'),
                        Some(other) => out.push(other),
                        None => {}
                    }
                } else {
                    out.push(c);
                }
            }
            i = end;
        } else if bytes[i].is_ascii_whitespace() {
            i += 1;
        } else {
            return None;
        }
    }
    Some(out)
}

/// `text` without white space, for comparing expressions.
fn tight(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn crc_in(args: &str) -> Option<u32> {
    let at = args.find("CRC(")? + 4;
    let hex: String =
        args[at..].chars().take_while(|c| *c != ')').filter(|c| !c.is_whitespace()).collect();
    u32::from_str_radix(&hex, 16).ok()
}

fn parse_file(text: &str, mame: &mut Mame) {
    let text = strip(text);
    let mut calls = Calls { text: &text, at: 0 };
    while let Some((name, args)) = calls.next() {
        match (name, args) {
            ("ROM_START", Some(args)) => {
                let set = args.trim().to_owned();
                let mut tokens = Vec::new();
                for (name, args) in calls.by_ref() {
                    if name == "ROM_END" {
                        break;
                    }
                    tokens.push(token(name, args));
                }
                mame.roms.insert(set, tokens);
            }
            ("GAME" | "GAMEL", Some(args)) => {
                let a = arguments(args);
                if a.len() < 11 {
                    continue;
                }
                let parent = a[2].trim();
                mame.games.push(Game {
                    name: a[1].clone(),
                    parent: (parent != "0").then(|| parent.to_owned()),
                    year: a[0].clone(),
                    machine: a[3].clone(),
                    init: a[6].clone(),
                    manufacturer: literal(&a[8]).unwrap_or_default(),
                    description: literal(&a[9]).unwrap_or_default(),
                });
            }
            _ => {}
        }
    }
}

fn token(name: &str, args: Option<&str>) -> Token {
    let Some(text) = args else { return Token::Other(name.to_owned()) };
    let list = arguments(text);
    if name.starts_with("ROM_REGION") {
        return Token::Region {
            size: tight(list.first().map_or("", String::as_str)),
            tag: list.get(1).and_then(|t| literal(t)).unwrap_or_default(),
        };
    }
    if (name.starts_with("ROM_LOAD") || name.starts_with("ROMX_LOAD"))
        && let Some(file) = list.first().and_then(|a| literal(a))
    {
        return Token::Rom {
            macro_name: name.to_owned(),
            name: file,
            offset: tight(list.get(1).map_or("", String::as_str)),
            length: tight(list.get(2).map_or("", String::as_str)),
            crc: crc_in(text),
            no_dump: text.contains("NO_DUMP"),
        };
    }
    Token::Other(format!("{name}({})", tight(text)))
}

/// Whether two ROM blocks load the same places: the same regions and the same loads, at the
/// same offsets and sizes, and the same other statements.
fn same_layout(a: &[Token], b: &[Token]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| match (a, b) {
            (
                Token::Rom { macro_name: m, offset: o, length: l, .. },
                Token::Rom { macro_name: m2, offset: o2, length: l2, .. },
            ) => m == m2 && o == o2 && l == l2,
            (a, b) => a == b,
        })
}

fn generate(mame: &Mame) -> (String, String) {
    let sets: Vec<&'static RomSetDesc> = cab_drivers::registry::all_rom_sets()
        .into_iter()
        .filter(|d| d.driver_id != cab_drivers::test_board::DRIVER_ID)
        .collect();
    let by_name: HashMap<&str, &'static RomSetDesc> =
        sets.iter().map(|d| (d.shortname, *d)).collect();
    let games: HashMap<&str, &Game> = mame.games.iter().map(|g| (g.name.as_str(), g)).collect();

    let mut listed: BTreeMap<(String, String), (u32, u32)> = BTreeMap::new();
    let mut unlisted = 0usize;
    for desc in &sets {
        let Some(tokens) = mame.roms.get(desc.shortname) else { continue };
        for rom in desc.regions.iter().flat_map(|r| r.entries) {
            if rom.crc32 != 0
                || rom.flags.contains(RomFlags::FILL)
                || rom.flags.contains(RomFlags::NO_DUMP)
            {
                continue;
            }
            let mut crcs: Vec<u32> = tokens
                .iter()
                .filter_map(|t| match t {
                    Token::Rom { name, crc, .. } if name.eq_ignore_ascii_case(rom.name) => *crc,
                    _ => None,
                })
                .collect();
            crcs.sort_unstable();
            crcs.dedup();
            if let [crc] = crcs[..] {
                listed.insert(
                    (desc.shortname.to_owned(), rom.name.to_owned()),
                    (rom.size as u32, crc),
                );
            } else {
                unlisted += 1;
            }
        }
    }

    let mut skipped: BTreeMap<&str, usize> = BTreeMap::new();
    let mut revisions = Vec::new();
    for game in &mame.games {
        let Some(parent) = game.parent.as_deref() else { continue };
        let Some(&parent_desc) = by_name.get(parent) else { continue };
        if by_name.contains_key(game.name.as_str()) {
            continue;
        }
        if not_listed(&game.name) || not_listed(parent) {
            *skipped.entry("not listed (apps/cabemu-lab/not-listed.tsv)").or_default() += 1;
            continue;
        }
        let Some(tokens) = mame.roms.get(&game.name) else {
            *skipped.entry("no ROM_START block").or_default() += 1;
            continue;
        };
        let mut bases: Vec<&'static RomSetDesc> = sets
            .iter()
            .copied()
            .filter(|d| d.canonical_parent() == parent_desc.canonical_parent())
            .collect();
        bases.sort_by_key(|d| (d.shortname != parent, d.is_clone(), d.shortname));
        let mut why = "no set of the game has the same ROM layout";
        let mut found = None;
        for base in bases {
            let Some(base_tokens) = mame.roms.get(base.shortname) else { continue };
            if !same_layout(base_tokens, tokens) {
                continue;
            }
            let same_board = games
                .get(base.shortname)
                .is_some_and(|b| b.machine == game.machine && b.init == game.init);
            if !same_board {
                why = "same layout, but another machine or initialisation";
                continue;
            }
            let swaps: Vec<(&str, u32, &str, u32, bool)> = base_tokens
                .iter()
                .zip(tokens)
                .filter_map(|(b, c)| match (b, c) {
                    (
                        Token::Rom { name: bn, crc: bc, .. },
                        Token::Rom { name: cn, crc: cc, no_dump, .. },
                    ) if bn != cn || bc != cc => {
                        Some((bn.as_str(), bc.unwrap_or(0), cn.as_str(), cc.unwrap_or(0), *no_dump))
                    }
                    _ => None,
                })
                .collect();
            // The names of the base's ROMs in its PLD regions, which the boards do not use.
            let mut plds: HashSet<&str> = HashSet::new();
            let mut in_plds = false;
            for t in base_tokens {
                match t {
                    Token::Region { tag, .. } => in_plds = cab_rom::is_pld_region(tag),
                    Token::Rom { name, .. } if in_plds => {
                        plds.insert(name);
                    }
                    _ => {}
                }
            }
            let known: HashSet<&str> =
                base.regions.iter().flat_map(|r| r.entries).map(|e| e.name).collect();
            let used =
                swaps.iter().filter(|s| known.iter().any(|k| k.eq_ignore_ascii_case(s.0))).count();
            if used == 0 {
                why = "same ROMs as a set here";
                continue;
            }
            found = Some((base, swaps));
            break;
        }
        match found {
            Some((base, swaps)) => {
                revisions.push((game, parent_desc.canonical_parent(), base, swaps))
            }
            None => *skipped.entry(why).or_default() += 1,
        }
    }
    revisions.sort_by(|a, b| a.0.name.cmp(&b.0.name));

    let mut out = String::from(
        "//! Generated by `cabemu-dev mame-listed` from MAME 0.289's drivers: do not edit.\n\
         //!\n\
         //! [`REVISIONS`]: the clones and revisions MAME lists for supported games that are not sets of\n\
         //! their own here, and whose ROMs sit where a supported set's do. [`LISTED_CRCS`]: CRC-32s for\n\
         //! manifest entries that have none.\n\n\
         use cab_rom::{ListedCrc, Revision, RomSwap};\n\n\
         /// Revisions of supported games, each played on its base set's board.\n\
         pub static REVISIONS: &[Revision] = &[\n",
    );
    for (game, parent, base, swaps) in &revisions {
        let _ = writeln!(
            out,
            "    Revision {{ shortname: {:?}, parent: {:?}, base: {:?}, description: {:?}, year: {:?}, manufacturer: {:?}, swaps: &[",
            game.name, parent, base.shortname, game.description, game.year, game.manufacturer
        );
        for (base_name, base_crc, name, crc, no_dump) in swaps {
            let _ = writeln!(
                out,
                "        RomSwap {{ base_name: {base_name:?}, base_crc32: {base_crc:#010x}, name: {name:?}, crc32: {crc:#010x}, no_dump: {no_dump} }},"
            );
        }
        out.push_str("    ] },\n");
    }
    out.push_str(
        "];\n\n/// CRC-32s that MAME lists for ROMs whose manifest entry has none, sorted by set and name.\n\
         pub static LISTED_CRCS: &[ListedCrc] = &[\n",
    );
    for ((set, name), (size, crc)) in &listed {
        let _ = writeln!(
            out,
            "    ListedCrc {{ set: {set:?}, name: {name:?}, size: {size:#x}, crc32: {crc:#010x} }},"
        );
    }
    out.push_str("];\n");

    let mut report = format!(
        "MAME: {} GAME lines, {} ROM blocks. Sets here: {}.\nrevisions added: {}\nlisted CRC-32s: {} ({} manifest entries without a CRC-32 have none in MAME either, or several)",
        mame.games.len(),
        mame.roms.len(),
        sets.len(),
        revisions.len(),
        listed.len(),
        unlisted
    );
    for (why, n) in &skipped {
        let _ = write!(report, "\nclones not added, {why}: {n}");
    }
    (out, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r#"
// ROM_START( commented ) ROM_END
ROM_START( game )
    ROM_REGION( 0x10000, "maincpu", 0 )
    ROM_LOAD( "a.1", 0x0000, 0x8000, CRC(12345678) SHA1(00) )
    ROM_LOAD16_BYTE( "b.2", 0x8000, 0x4000, CRC(9abcdef0) SHA1(00) )
    ROM_CONTINUE( 0x0000, 0x4000 )
ROM_END
ROM_START( gamea ) /* a revision */
    ROM_REGION( 0x10000, "maincpu", 0 )
    ROM_LOAD( "a1.1", 0x0000, 0x8000, CRC(0000beef) SHA1(00) )
    ROM_LOAD16_BYTE( "b.2", 0x8000, 0x4000, NO_DUMP )
    ROM_CONTINUE( 0x0000, 0x4000 )
ROM_END
GAME( 1987, gamea, game, board, board, state, empty_init, ROT0, "Maker, Inc.", "Game \"A\" (rev)", 0 )
"#;

    #[test]
    fn rom_blocks_and_game_lines_are_read_from_source() {
        let mut mame = Mame::default();
        parse_file(SOURCE, &mut mame);
        assert_eq!(mame.roms.len(), 2);
        let (a, b) = (&mame.roms["game"], &mame.roms["gamea"]);
        assert!(same_layout(a, b));
        assert!(matches!(&b[1], Token::Rom { name, crc: Some(0xbeef), .. } if name == "a1.1"));
        assert!(matches!(&b[2], Token::Rom { no_dump: true, crc: None, .. }));
        let game = &mame.games[0];
        assert_eq!((game.name.as_str(), game.parent.as_deref()), ("gamea", Some("game")));
        assert_eq!(game.manufacturer, "Maker, Inc.");
        assert_eq!(game.description, "Game \"A\" (rev)");
        let mut other = a.clone();
        other.pop();
        assert!(!same_layout(&other, b), "a block that loads something else is another layout");
    }
}
