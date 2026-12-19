//! **Which set a `.zip` holds, and where each of its ROMs is.** Names are unreliable: MAME
//! renames sets and revisions between versions, forks repack them, and players mix split, merged
//! and non-merged archives. A ROM's CRC-32 and size, read from an archive's central directory,
//! are not. So every set is ranked by how much of it the archive and its folder hold, and the
//! sets that can be loaded whole are tried in that order ([`rank_sets`], [`Plan`]).
//!
//! Each required ROM is looked for in this order: by CRC-32 and size in the archive itself (in
//! the set's own sub-folder first, as merged archives keep clones), in its parent's and its
//! BIOS's archive, then in any archive the source can reach ([`RomSource::rom_index`]); then
//! by name and size in the archive, its parent's and its BIOS's, where a copy whose CRC-32
//! differs (another dump of the same chip) is used and reported as a warning.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use forge_zip::{Archive, Entry};

use crate::hash::canonical_parent_id;
use crate::index::RomIndex;
use crate::loader::{LoadedRomSet, MAX_ROM_ENTRY_BYTES, is_pld_region, place_rom};
use crate::{RomEntry, RomFlags, RomIdentity, RomRegionDesc, RomSetDesc, RomSource};

/// A clone or revision that MAME lists for a supported game, whose ROMs sit where a supported
/// set's do: it plays on that set's board, with some of the set's ROMs swapped for its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revision {
    /// MAME's name for it (its archive's name).
    pub shortname: &'static str,
    /// Its parent set.
    pub parent: &'static str,
    /// The supported set whose board and layout it uses.
    pub base: &'static str,
    /// Player-facing title.
    pub description: &'static str,
    /// Release year.
    pub year: &'static str,
    /// Manufacturer.
    pub manufacturer: &'static str,
    /// The ROMs of `base` that it has in other versions.
    pub swaps: &'static [RomSwap],
}

/// One ROM of a [`Revision`] in the place of one of its base set's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RomSwap {
    /// The base set's ROM it stands for.
    pub base_name: &'static str,
    /// The base set's CRC-32 of that ROM.
    pub base_crc32: u32,
    /// Its own file name.
    pub name: &'static str,
    /// Its CRC-32.
    pub crc32: u32,
    /// MAME knows no dump of it.
    pub no_dump: bool,
}

/// A CRC-32 that MAME lists for a ROM whose manifest entry has none (`crc32: 0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListedCrc {
    /// The set.
    pub set: &'static str,
    /// The ROM's file name.
    pub name: &'static str,
    /// The ROM's size.
    pub size: u32,
    /// Its CRC-32.
    pub crc32: u32,
}

/// What identification and loading can choose from.
#[derive(Clone, Copy, Debug, Default)]
pub struct Catalog<'a> {
    /// Every supported set.
    pub sets: &'a [&'static RomSetDesc],
    /// Every known revision of a supported set that is not one of `sets`.
    pub revisions: &'a [Revision],
    /// CRC-32s for manifest entries that have none, sorted by set and name.
    pub listed: &'a [ListedCrc],
}

impl<'a> Catalog<'a> {
    /// A catalog of sets alone.
    #[must_use]
    pub const fn of_sets(sets: &'a [&'static RomSetDesc]) -> Self {
        Self { sets, revisions: &[], listed: &[] }
    }

    fn crc_of(&self, set: &str, rom: &RomEntry) -> u32 {
        if rom.crc32 != 0 || self.listed.is_empty() {
            return rom.crc32;
        }
        let found = self
            .listed
            .binary_search_by(|l| (l.set, l.name).cmp(&(set, rom.name)))
            .ok()
            .map(|i| self.listed[i]);
        found.filter(|l| rom.size == 0 || l.size as usize == rom.size).map_or(0, |l| l.crc32)
    }
}

/// The set a revision is played as: its base set with the revision's ROMs, and its title.
/// Made once per revision and kept.
fn revision_desc(rev: &Revision, base: &'static RomSetDesc) -> &'static RomSetDesc {
    static MADE: OnceLock<Mutex<HashMap<&'static str, &'static RomSetDesc>>> = OnceLock::new();
    let mut made = MADE.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner);
    made.entry(rev.shortname).or_insert_with(|| {
        let regions: Vec<RomRegionDesc> = base
            .regions
            .iter()
            .map(|region| {
                let entries: Vec<RomEntry> = region
                    .entries
                    .iter()
                    .map(|rom| {
                        let swap = rev.swaps.iter().find(|s| {
                            s.base_name.eq_ignore_ascii_case(rom.name)
                                && (s.base_crc32 == rom.crc32 || rom.crc32 == 0)
                        });
                        match swap {
                            Some(s) => RomEntry {
                                name: s.name,
                                crc32: s.crc32,
                                flags: if s.no_dump {
                                    rom.flags.with(RomFlags::NO_DUMP)
                                } else {
                                    rom.flags
                                },
                                ..*rom
                            },
                            None => *rom,
                        }
                    })
                    .collect();
                RomRegionDesc { entries: Box::leak(entries.into_boxed_slice()), ..*region }
            })
            .collect();
        Box::leak(Box::new(RomSetDesc {
            description: rev.description,
            year: rev.year,
            manufacturer: rev.manufacturer,
            regions: Box::leak(regions.into_boxed_slice()),
            ..*base
        }))
    })
}

/// Where one ROM of a plan is read from.
#[derive(Clone, Debug)]
enum From {
    /// The archive being loaded, by entry index.
    Own(usize),
    /// Another archive the source reaches, by its file name, and the entry.
    Other { archive: String, entry: Entry },
}

#[derive(Clone, Debug)]
struct Slot {
    from: From,
    /// Why the copy may differ from the listed dump: a copy found by name whose CRC-32 or size
    /// differs. A larger copy whose first part is the listed dump is the listed dump.
    near: Option<String>,
    /// The listed CRC-32 (`0` when none is listed).
    listed: u32,
}

/// One way to load an archive: a set, and where each of its ROMs is.
#[derive(Clone, Debug)]
pub struct Plan {
    desc: &'static RomSetDesc,
    name: &'static str,
    parent: Option<&'static str>,
    identity: RomIdentity,
    named: bool,
    /// Per ROM of `desc`, in order: where it is (`None` for fills and absent optional ROMs).
    slots: Vec<Option<Slot>>,
    missing: Vec<String>,
    own: usize,
    family: usize,
    folder: usize,
    near: usize,
    borrowed: Vec<String>,
    /// Whether the archive's own checksums show that it is this set ([`shows_set`]).
    shown: bool,
    /// How many of the set's ROMs the archive has in a changed version, when it is loaded as a
    /// modified version of the set ([`as_modified`]).
    changed: usize,
}

impl Plan {
    /// The set the board is given.
    #[must_use]
    pub const fn desc(&self) -> &'static RomSetDesc {
        self.desc
    }

    /// MAME's name of the set or revision.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The set's identity (a revision's own name and title).
    #[must_use]
    pub fn identity(&self) -> &RomIdentity {
        &self.identity
    }

    /// Whether every required ROM was found.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }

    /// The required ROMs found nowhere, as `name (CRC xxxxxxxx, N bytes)`.
    #[must_use]
    pub fn missing(&self) -> &[String] {
        &self.missing
    }

    /// That this is a modified version of the set, and how many ROMs differ, when it is.
    #[must_use]
    pub fn modified_note(&self) -> Option<String> {
        (self.changed > 0).then(|| {
            let (s, differ) = if self.changed == 1 { ("", "differs") } else { ("s", "differ") };
            format!(
                "a modified version of {}: {} ROM{s} {differ}",
                self.identity.description, self.changed
            )
        })
    }

    /// The ROMs whose copy differs from the dump the set lists.
    #[must_use]
    pub fn warnings(&self) -> Vec<String> {
        self.modified_note()
            .into_iter()
            .chain(self.slots.iter().flatten().filter_map(|s| s.near.clone()))
            .collect()
    }

    /// How many ROMs come from the archive itself, from its parent's and BIOS's, from other
    /// archives, and as other dumps than the listed ones.
    #[must_use]
    pub const fn counts(&self) -> [usize; 4] {
        [self.own, self.family, self.folder, self.near]
    }

    /// The archives besides this one, its parent's and its BIOS's that ROMs are read from.
    #[must_use]
    pub fn borrowed(&self) -> &[String] {
        &self.borrowed
    }

    /// Reads the plan's ROMs and builds the set's regions. `zip` is the archive that was ranked.
    ///
    /// # Errors
    /// Returns an error if a ROM is missing, cannot be read, fails its CRC-32, or does not fit
    /// its region.
    pub fn load(&self, zip: &[u8], source: &dyn RomSource) -> Result<LoadedRomSet, String> {
        if !self.missing.is_empty() {
            return Err(missing_message(self));
        }
        let primary = Archive::open(zip)?;
        let mut whole: HashMap<String, Option<Vec<u8>>> = HashMap::new();
        let mut regions = BTreeMap::new();
        let mut warnings: Vec<String> = self.modified_note().into_iter().collect();
        let mut slots = self.slots.iter();
        for region in self.desc.regions {
            let mut buf = vec![region.fill_byte; region.total_size];
            for rom in region.entries {
                let slot = slots.next().and_then(Option::as_ref);
                if rom.flags.contains(RomFlags::FILL) {
                    let end = rom.offset.saturating_add(rom.size).min(buf.len());
                    if rom.offset < end {
                        buf[rom.offset..end].fill(region.fill_byte);
                    }
                    continue;
                }
                let Some(slot) = slot else { continue };
                let limit = (rom.size as u64).max(MAX_ROM_ENTRY_BYTES);
                let mut data = match &slot.from {
                    From::Own(idx) => primary.read_entry(*idx, limit)?,
                    From::Other { archive, entry } => {
                        read_other(source, &mut whole, archive, entry, limit)?
                    }
                };
                if rom.size > 0 && data.len() > rom.size {
                    data.truncate(rom.size);
                }
                if let Some(near) = &slot.near
                    && (slot.listed == 0 || crate::crc32(&data) != slot.listed)
                {
                    warnings.push(near.clone());
                }
                place_rom(&mut buf, rom, data)?;
            }
            regions.insert(region.name.to_owned(), buf);
        }
        let mut set = LoadedRomSet::new(
            self.desc,
            canonical_parent_id(self.desc.canonical_parent()),
            regions,
            warnings,
            self.borrowed.clone(),
        );
        set.modified = self.modified_note();
        Ok(set)
    }

    /// Orders plans: complete ones first; among those, the ones that need no archive but this
    /// one and its parent's and BIOS's, then the one the archive's name names, the fewest
    /// differing dumps, the fewest ROMs from other archives, a parent before a clone, and the
    /// most ROMs from the archive itself. Incomplete ones follow, named first, then by the
    /// fewest missing ROMs.
    fn rank_key(&self) -> impl Ord + use<> {
        let complete = self.is_complete();
        (
            !complete,
            complete && self.folder > 0,
            !self.named,
            if complete { (self.near, self.folder, self.parent.is_some()) } else { (0, 0, false) },
            self.missing.len(),
            std::cmp::Reverse(self.own),
            self.name,
        )
    }
}

fn read_other(
    source: &dyn RomSource,
    whole: &mut HashMap<String, Option<Vec<u8>>>,
    archive: &str,
    entry: &Entry,
    limit: u64,
) -> Result<Vec<u8>, String> {
    if let Some(read) = source.read_entry(archive, entry, limit) {
        return read;
    }
    let bytes = whole
        .entry(archive.to_ascii_lowercase())
        .or_insert_with(|| source.read_archive(archive))
        .as_deref()
        .ok_or_else(|| format!("cannot read '{archive}'"))?;
    let other = Archive::open(bytes)?;
    let idx = other
        .entries()
        .iter()
        .position(|e| e.name() == entry.name() && e.crc32() == entry.crc32())
        .ok_or_else(|| format!("'{}' is no longer in '{archive}'", entry.name()))?;
    other.read_entry(idx, limit)
}

fn missing_message(plan: &Plan) -> String {
    const SHOWN: usize = 12;
    let mut list = plan.missing.iter().take(SHOWN).cloned().collect::<Vec<_>>().join(", ");
    if plan.missing.len() > SHOWN {
        list.push_str(&format!(" and {} more", plan.missing.len() - SHOWN));
    }
    format!(
        "set '{}' ({}) needs {} ROM{} found in no archive here: {list}",
        plan.name,
        plan.identity.description,
        plan.missing.len(),
        if plan.missing.len() == 1 { "" } else { "s" },
    )
}

/// Says why none of `plans` could be loaded: the best one's missing ROMs, or the errors of
/// those that were tried (`tried`: a set's name and its error).
#[must_use]
pub fn refusal(label: Option<&str>, plans: &[Plan], tried: &[(String, String)]) -> String {
    let label = label.unwrap_or("archive");
    let mut out = format!("cannot load '{label}'");
    if let Some((name, why)) = tried.first() {
        out.push_str(&format!(": set '{name}' {why}"));
        for (name, why) in tried.iter().skip(1).take(2) {
            out.push_str(&format!("; also tried '{name}': {why}"));
        }
    } else if let Some(best) = plans.first() {
        out.push_str(&format!(": {}", missing_message(best)));
        if let Some(p) = best.parent.filter(|_| !best.named || best.family == 0) {
            out.push_str(&format!(" (a clone of '{p}': its ROMs may be in '{p}.zip')"));
        }
        let others: Vec<String> = plans
            .iter()
            .skip(1)
            .take(3)
            .map(|p| format!("'{}' lacks {}", p.name, p.missing.len()))
            .collect();
        if !others.is_empty() {
            out.push_str(&format!("; also tried {}", others.join(", ")));
        }
    }
    out
}

/// The archives a ranking reads besides the one ranked, listed once each.
struct Reach<'s> {
    source: &'s dyn RomSource,
    listings: RefCell<HashMap<String, Option<Arc<Vec<Entry>>>>>,
}

impl Reach<'_> {
    fn listing(&self, archive: &str) -> Option<Arc<Vec<Entry>>> {
        self.listings
            .borrow_mut()
            .entry(archive.to_ascii_lowercase())
            .or_insert_with(|| self.source.archive_entries(archive).map(Arc::new))
            .clone()
    }
}

fn by_crc<'e>(
    entries: &'e [Entry],
    crc: u32,
    size: usize,
    sub: Option<&str>,
) -> Option<(usize, &'e Entry)> {
    let fits =
        |e: &Entry| !e.is_dir() && e.crc32() == crc && (size == 0 || e.size() == size as u64);
    if let Some(sub) = sub {
        let prefix = format!("{sub}/");
        let found = entries
            .iter()
            .enumerate()
            .find(|(_, e)| fits(e) && e.name().to_ascii_lowercase().starts_with(&prefix));
        if found.is_some() {
            return found;
        }
    }
    entries.iter().enumerate().find(|(_, e)| fits(e))
}

fn by_name<'e>(
    entries: &'e [Entry],
    rom: &RomEntry,
    sub: Option<&str>,
) -> Option<(usize, &'e Entry)> {
    let size = rom.size as u64;
    let named = |e: &Entry, exact_path: bool| {
        !e.is_dir()
            && if exact_path {
                sub.is_some_and(|sub| e.name().eq_ignore_ascii_case(&format!("{sub}/{}", rom.name)))
            } else {
                basename(e.name()).eq_ignore_ascii_case(rom.name)
            }
    };
    // The listed size first, in the set's own sub-folder first; then a larger copy, which older
    // sets have where MAME now lists the first part only (an overdump).
    for fits in [
        |e: &Entry, size: u64| size == 0 || e.size() == size,
        |e: &Entry, size: u64| e.size() > size,
    ] {
        for exact_path in [true, false] {
            let found =
                entries.iter().enumerate().find(|(_, e)| named(e, exact_path) && fits(e, size));
            if found.is_some() {
                return found;
            }
        }
    }
    None
}

fn basename(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

fn stem(name: &str) -> Option<String> {
    let base = basename(name);
    let stem = if crate::index::is_zip_name(base) { &base[..base.len() - 4] } else { base };
    (!stem.is_empty()).then(|| stem.to_ascii_lowercase())
}

/// A set to try: the set the board gets, MAME's name for it and its parent.
#[derive(Clone, Copy)]
struct Candidate {
    desc: &'static RomSetDesc,
    name: &'static str,
    parent: Option<&'static str>,
    description: &'static str,
}

fn required(rom: &RomEntry, optional_region: bool) -> bool {
    !(optional_region
        || rom.flags.contains(RomFlags::FILL)
        || rom.flags.contains(RomFlags::OPTIONAL)
        || rom.flags.contains(RomFlags::NO_DUMP))
}

#[allow(clippy::too_many_arguments)]
fn plan_for(
    cand: Candidate,
    catalog: &Catalog<'_>,
    primary: &[Entry],
    label: Option<&str>,
    stem: Option<&str>,
    reach: &Reach<'_>,
    index: Option<&RomIndex>,
    shared: &HashSet<(u32, u64)>,
) -> Plan {
    let desc = cand.desc;
    let sub = cand.parent.map(|_| cand.name);
    let parent = cand.parent.map(|p| format!("{p}.zip"));
    let bios = desc.bios.map(|b| format!("{b}.zip"));
    let family: Vec<(String, Arc<Vec<Entry>>)> = [parent, bios]
        .into_iter()
        .flatten()
        .filter(|name| label.is_none_or(|l| !basename(l).eq_ignore_ascii_case(name)))
        .filter_map(|name| reach.listing(&name).map(|l| (name, l)))
        .collect();
    let mut plan = Plan {
        desc,
        name: cand.name,
        parent: cand.parent,
        identity: RomIdentity {
            id: canonical_parent_id(desc.canonical_parent()),
            shortname: cand.name.to_owned(),
            parent: desc.canonical_parent().to_owned(),
            description: cand.description.to_owned(),
            driver_id: desc.driver_id.to_owned(),
        },
        named: stem.is_some_and(|s| s.eq_ignore_ascii_case(cand.name)),
        slots: Vec::new(),
        missing: Vec::new(),
        own: 0,
        family: 0,
        folder: 0,
        near: 0,
        borrowed: Vec::new(),
        shown: false,
        changed: 0,
    };
    for region in desc.regions {
        let optional_region = is_pld_region(region.name);
        for rom in region.entries {
            if rom.flags.contains(RomFlags::FILL) {
                plan.slots.push(None);
                continue;
            }
            let crc = catalog.crc_of(desc.shortname, rom);
            let slot = find_rom(rom, crc, sub, primary, &family, index, label, &mut plan);
            if slot.is_none() && required(rom, optional_region) {
                plan.missing.push(format!("{} (CRC {crc:08x}, {} bytes)", rom.name, rom.size));
            }
            plan.slots.push(slot);
        }
    }
    plan.borrowed.sort();
    plan.borrowed.dedup();
    plan.shown = shows_set(&plan, primary, &family, shared);
    plan
}

/// Whether the archive's contents show that it is `plan`'s set, whatever it is named. File names
/// such as `1.bin` and chips that many games share show nothing: one of its ROMs, by checksum,
/// has to be this game's alone, and those found by checksum have to be half of the archive, or
/// half of the set, or all that the set's parent and BIOS do not have.
fn shows_set(
    plan: &Plan,
    primary: &[Entry],
    family: &[(String, Arc<Vec<Entry>>)],
    shared: &HashSet<(u32, u64)>,
) -> bool {
    let mut wanted = 0usize;
    let mut found = 0usize;
    let mut alone = false;
    let mut needed = false;
    let mut used = HashSet::new();
    let roms = plan.desc.regions.iter().flat_map(|region| {
        let optional = is_pld_region(region.name);
        region.entries.iter().map(move |rom| (rom, optional))
    });
    for ((rom, optional), slot) in roms.zip(&plan.slots) {
        if !required(rom, optional) || rom.flags.contains(RomFlags::BIOS) {
            continue;
        }
        wanted += 1;
        let Some(Slot { from: From::Own(idx), near: None, .. }) = slot else { continue };
        let entry = &primary[*idx];
        found += 1;
        used.insert(*idx);
        alone |= !shared.contains(&(entry.crc32(), entry.size()));
        needed |= !family.iter().any(|(_, entries)| {
            entries.iter().any(|e| e.crc32() == entry.crc32() && e.size() == entry.size())
        });
    }
    let held = primary.iter().filter(|e| !e.is_dir()).count();
    let whole = plan.is_complete() && plan.near == 0 && plan.folder == 0 && needed;
    alone && (used.len() * 2 >= held || found * 2 >= wanted || whole)
}

/// The chip's place on the board, which many ROM files are named for (`12f` of `ffj_36.12f`).
fn board_place(name: &str) -> Option<String> {
    let (_, place) = basename(name).rsplit_once('.')?;
    let place = place.to_ascii_lowercase();
    let place_like = place.bytes().any(|b| b.is_ascii_digit())
        && place.bytes().any(|b| b.is_ascii_alphabetic())
        && place.len() <= 4;
    place_like.then_some(place)
}

/// `plan` as a modified version of its set (a hack, a translation): the archive itself holds at
/// least half of the bytes of the set's required ROMs exactly, and has the others with other
/// contents, under their name or their chip's place on the board, at their size. What the folder
/// holds counts for nothing here: it says nothing of this archive. Returns the bytes that are
/// exact with the plan.
fn as_modified(mut plan: Plan, primary: &[Entry]) -> Option<(u64, Plan)> {
    let roms: Vec<(&RomEntry, bool)> = plan
        .desc
        .regions
        .iter()
        .flat_map(|region| {
            let optional = is_pld_region(region.name);
            region.entries.iter().map(move |rom| (rom, required(rom, optional)))
        })
        .collect();
    let exact = |slot: &Option<Slot>| match slot {
        Some(Slot { from: From::Own(idx), near: None, .. }) => Some(*idx),
        _ => None,
    };
    let used: HashSet<usize> = plan.slots.iter().filter_map(exact).collect();
    let left: Vec<(usize, &Entry)> =
        primary.iter().enumerate().filter(|(i, e)| !e.is_dir() && !used.contains(i)).collect();
    let (mut wanted, mut own) = (0u64, 0u64);
    for (&(rom, needed), slot) in roms.iter().zip(&mut plan.slots) {
        if !needed || rom.flags.contains(RomFlags::BIOS) {
            continue;
        }
        let size = rom.size as u64;
        wanted += size;
        if exact(slot).is_some() {
            own += size;
            continue;
        }
        let of_size = || left.iter().filter(|(_, e)| e.size() == size);
        let named = of_size().find(|(_, e)| basename(e.name()).eq_ignore_ascii_case(rom.name));
        let placed = || {
            let place = board_place(rom.name)?;
            let mut at = of_size().filter(|(_, e)| board_place(e.name()).as_ref() == Some(&place));
            at.next().filter(|_| at.next().is_none())
        };
        if let Some(&(idx, e)) = named.or_else(placed) {
            let near = format!("{} is changed (CRC {:08x} in {})", rom.name, e.crc32(), e.name());
            *slot = Some(Slot { from: From::Own(idx), near: Some(near), listed: 0 });
            plan.changed += 1;
        }
    }
    let whole = roms.iter().zip(&plan.slots).all(|(&(_, needed), slot)| !needed || slot.is_some());
    if !whole || plan.changed == 0 || own * 2 < wanted {
        return None;
    }
    plan.missing.clear();
    // The changed ROMs took the place of copies found elsewhere: count what is left.
    let from = |archive: &str| {
        let slots = plan.slots.iter().flatten();
        slots.filter(|s| matches!(&s.from, From::Other { archive: a, .. } if a == archive)).count()
    };
    let borrowed: Vec<(String, usize)> =
        plan.borrowed.iter().map(|a| (a.clone(), from(a))).filter(|(_, n)| *n > 0).collect();
    let own_slots = |s: &&Slot| matches!(s.from, From::Own(_)) && s.near.is_none();
    let (slots, changed) = (plan.slots.iter().flatten(), plan.changed);
    (plan.own, plan.near) = (slots.clone().filter(own_slots).count(), changed);
    plan.folder = borrowed.iter().map(|(_, n)| n).sum();
    plan.family = slots.count() - plan.own - changed - plan.folder;
    plan.borrowed = borrowed.into_iter().map(|(a, _)| a).collect();
    Some((own, plan))
}

#[allow(clippy::too_many_arguments)]
fn find_rom(
    rom: &RomEntry,
    crc: u32,
    sub: Option<&str>,
    primary: &[Entry],
    family: &[(String, Arc<Vec<Entry>>)],
    index: Option<&RomIndex>,
    label: Option<&str>,
    plan: &mut Plan,
) -> Option<Slot> {
    if crc != 0 {
        if let Some((idx, _)) = by_crc(primary, crc, rom.size, sub) {
            plan.own += 1;
            return Some(Slot { from: From::Own(idx), near: None, listed: crc });
        }
        for (archive, entries) in family {
            if let Some((_, e)) = by_crc(entries, crc, rom.size, None) {
                plan.family += 1;
                let from = From::Other { archive: archive.clone(), entry: e.clone() };
                return Some(Slot { from, near: None, listed: crc });
            }
        }
    }
    let near = |e: &Entry, at: &str| {
        if rom.size > 0 && e.size() > rom.size as u64 {
            Some(format!(
                "{} in {at} is {} bytes where {} are listed, and its first part is another dump (listed CRC {crc:08x})",
                rom.name,
                e.size(),
                rom.size
            ))
        } else {
            (crc != 0 && e.crc32() != crc).then(|| {
                format!(
                    "{} in {at} is another dump than the one listed (CRC {:08x}, listed {crc:08x})",
                    rom.name,
                    e.crc32()
                )
            })
        }
    };
    if let Some((idx, e)) = by_name(primary, rom, sub) {
        let near = near(e, "the archive");
        if near.is_some() {
            plan.near += 1;
        } else {
            plan.own += 1;
        }
        return Some(Slot { from: From::Own(idx), near, listed: crc });
    }
    for (archive, entries) in family {
        if let Some((_, e)) = by_name(entries, rom, None) {
            let near = near(e, archive);
            if near.is_some() {
                plan.near += 1;
            } else {
                plan.family += 1;
            }
            let from = From::Other { archive: archive.clone(), entry: e.clone() };
            return Some(Slot { from, near, listed: crc });
        }
    }
    if crc != 0
        && rom.size > 0
        && let Some((archive, e)) =
            index.and_then(|i| i.find(crc, rom.size as u64, label.map(basename)))
    {
        plan.folder += 1;
        plan.borrowed.push(archive.to_owned());
        return Some(Slot {
            from: From::Other { archive: archive.to_owned(), entry: e.clone() },
            near: None,
            listed: crc,
        });
    }
    None
}

/// Ranks every set of `catalog` that the archive `zip` may hold, best first ([`Plan`]): sets
/// the archive and the archives `source` reaches hold completely come first. A set is a
/// candidate when the archive's name is its name, or when the archive holds one of its ROMs
/// (by CRC-32 and size, or by name and at least its size).
///
/// A set that needs ROMs from archives other than its own, its parent's and its BIOS's is
/// dropped when the archive is not named after it and holds ROMs the set does not use, or one ROM
/// only: the archive is then another game that shares some chips, or a chip's own archive.
///
/// # Errors
/// Returns an error if `zip` is not a valid ZIP archive or matches no supported set.
pub fn rank_sets(
    zip: &[u8],
    label: Option<&str>,
    catalog: &Catalog<'_>,
    source: &dyn RomSource,
) -> Result<Vec<Plan>, String> {
    rank_entries(Archive::open(zip)?.entries(), label, catalog, source)
}

/// [`rank_sets`] from an archive's central directory alone: nothing is read or decompressed.
///
/// # Errors
/// Returns an error if the entries match no supported set.
pub fn rank_entries(
    primary: &[Entry],
    label: Option<&str>,
    catalog: &Catalog<'_>,
    source: &dyn RomSource,
) -> Result<Vec<Plan>, String> {
    let stem = label.and_then(stem);
    let held: HashSet<(u32, u64)> =
        primary.iter().filter(|e| !e.is_dir()).map(|e| (e.crc32(), e.size())).collect();
    let mut held_names: HashMap<String, u64> = HashMap::new();
    for e in primary.iter().filter(|e| !e.is_dir()) {
        let size = held_names.entry(basename(e.name()).to_ascii_lowercase()).or_default();
        *size = (*size).max(e.size());
    }

    // Which of the archive's ROMs sets of more than one game list.
    let mut lister: HashMap<(u32, u64), &str> = HashMap::new();
    let mut shared: HashSet<(u32, u64)> = HashSet::new();
    for desc in catalog.sets {
        for rom in desc.regions.iter().flat_map(|r| r.entries) {
            let key = (catalog.crc_of(desc.shortname, rom), rom.size as u64);
            if held.contains(&key)
                && *lister.entry(key).or_insert(desc.canonical_parent()) != desc.canonical_parent()
            {
                shared.insert(key);
            }
        }
    }

    let mut candidates = Vec::new();
    // The candidates that the archive itself holds half of, by bytes, exactly.
    let mut half_held = Vec::new();
    let mut consider = |cand: Candidate, name_set: &str| {
        let named = stem.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(cand.name));
        let mut hits = 0usize;
        let (mut wanted, mut exact) = (0u64, 0u64);
        for region in cand.desc.regions {
            let optional_region = is_pld_region(region.name);
            for rom in region.entries.iter().filter(|r| required(r, optional_region)) {
                let crc = catalog.crc_of(name_set, rom);
                let by_name = held_names
                    .get(&rom.name.to_ascii_lowercase())
                    .is_some_and(|&size| size >= rom.size as u64);
                let same = crc != 0 && held.contains(&(crc, rom.size as u64));
                hits += usize::from(same || by_name);
                if !rom.flags.contains(RomFlags::BIOS) {
                    wanted += rom.size as u64;
                    exact += if same { rom.size as u64 } else { 0 };
                }
            }
        }
        if named || hits > 0 {
            candidates.push(cand);
        }
        if exact > 0 && exact * 2 >= wanted {
            half_held.push(cand);
        }
    };
    for &desc in catalog.sets {
        let cand = Candidate {
            desc,
            name: desc.shortname,
            parent: desc.parent,
            description: desc.description,
        };
        consider(cand, desc.shortname);
    }
    for rev in catalog.revisions {
        if let Some(&base) = catalog.sets.iter().find(|d| d.shortname == rev.base) {
            let desc = revision_desc(rev, base);
            let cand = Candidate {
                desc,
                name: rev.shortname,
                parent: Some(rev.parent),
                description: rev.description,
            };
            consider(cand, base.shortname);
        }
    }
    if candidates.is_empty() {
        return Err(unsupported(primary, label));
    }

    let reach = Reach { source, listings: RefCell::new(HashMap::new()) };
    let all = |sets: &[Candidate], index: Option<&RomIndex>| -> Vec<Plan> {
        let plan = |&c: &Candidate| {
            plan_for(c, catalog, primary, label, stem.as_deref(), &reach, index, &shared)
        };
        sets.iter().map(plan).collect()
    };
    let rank = |index: Option<&RomIndex>| {
        let mut plans: Vec<Plan> =
            all(&candidates, index).into_iter().filter(|p| p.named || p.shown).collect();
        plans.sort_by_key(|p| p.rank_key());
        plans
    };
    // The last resort, for an archive that is neither named for a set nor whole as one.
    let modified = || {
        let index = source.rom_index();
        all(&half_held, index.as_deref())
            .into_iter()
            .filter_map(|p| as_modified(p, primary))
            .min_by_key(|(own, p)| (std::cmp::Reverse(*own), p.changed, p.parent.is_some(), p.name))
    };
    let mut plans = rank(None);
    let settled = plans.first().is_none_or(Plan::is_complete);
    if !settled && let Some(index) = source.rom_index() {
        plans = rank(Some(&index));
        let entries: HashSet<usize> =
            primary.iter().enumerate().filter(|(_, e)| !e.is_dir()).map(|(i, _)| i).collect();
        plans.retain(|p| {
            if p.folder == 0 || p.named {
                return true;
            }
            let used: HashSet<usize> = p
                .slots
                .iter()
                .flatten()
                .filter_map(|s| match s.from {
                    From::Own(i) => Some(i),
                    From::Other { .. } => None,
                })
                .collect();
            entries.len() > 1 && entries.is_subset(&used)
        });
    }
    if !half_held.is_empty()
        && !plans.iter().any(|p| p.named || p.is_complete())
        && let Some((_, plan)) = modified()
    {
        plans.insert(0, plan);
    }
    if plans.is_empty() {
        return Err(unsupported(primary, label));
    }
    Ok(plans)
}

fn unsupported(primary: &[Entry], label: Option<&str>) -> String {
    let mut rows: Vec<(String, u32, u64)> = primary
        .iter()
        .filter(|e| !e.is_dir())
        .map(|e| (e.name().to_ascii_lowercase(), e.crc32(), e.size()))
        .collect();
    rows.sort();
    let mut manifest = String::new();
    for (name, crc, size) in rows {
        manifest.push_str(&format!("{name}:{crc:08x}:{size}\n"));
    }
    let sig = &crate::sha1_hex(manifest.as_bytes())[..8];
    let label = label.unwrap_or("archive");
    format!("unsupported arcade ROM set '{label}' (manifest {sig})")
}

/// Loads the best set that `zip` holds: the plans of [`rank_sets`] that are complete, in
/// order, until one loads. Its warnings name the ROMs whose copy differs from the listed dump.
///
/// # Errors
/// Returns an error if no set is identified, or none can be loaded: which ROMs are missing
/// from which set, or why each that was tried failed.
pub fn load_best(
    zip: &[u8],
    label: Option<&str>,
    catalog: &Catalog<'_>,
    source: &dyn RomSource,
) -> Result<(LoadedRomSet, RomIdentity), String> {
    let plans = rank_sets(zip, label, catalog, source)?;
    let mut tried = Vec::new();
    for plan in plans.iter().filter(|p| p.is_complete()) {
        match plan.load(zip, source) {
            Ok(set) => return Ok((set, plan.identity.clone())),
            Err(e) => tried.push((plan.name.to_owned(), e)),
        }
    }
    Err(refusal(label, &plans, &tried))
}

/// The plan for one given set (no ranking): where each of its ROMs is.
pub(crate) fn plan_one(
    desc: &'static RomSetDesc,
    zip: &[u8],
    source: &dyn RomSource,
) -> Result<Plan, String> {
    let archive = Archive::open(zip)?;
    let reach = Reach { source, listings: RefCell::new(HashMap::new()) };
    let cand = Candidate {
        desc,
        name: desc.shortname,
        parent: desc.parent,
        description: desc.description,
    };
    let catalog = Catalog::default();
    let shared = HashSet::new();
    let plan = plan_for(cand, &catalog, archive.entries(), None, None, &reach, None, &shared);
    if plan.is_complete() {
        return Ok(plan);
    }
    Ok(match source.rom_index() {
        Some(index) => {
            plan_for(cand, &catalog, archive.entries(), None, None, &reach, Some(&index), &shared)
        }
        None => plan,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        EmptyRomSource, MemoryRomSource, Orientation, ScreenSpec, build_stored_zip, crc32,
    };

    fn rom(name: &'static str, data: &[u8], offset: usize) -> RomEntry {
        RomEntry { name, size: data.len(), crc32: crc32(data), offset, flags: RomFlags::NONE }
    }

    fn set(
        shortname: &'static str,
        parent: Option<&'static str>,
        roms: Vec<RomEntry>,
    ) -> &'static RomSetDesc {
        let total = roms.iter().map(|r| r.offset + r.size).max().unwrap_or(0);
        let entries: &'static [RomEntry] = Box::leak(roms.into_boxed_slice());
        let regions: &'static [RomRegionDesc] = Box::leak(Box::new([RomRegionDesc {
            name: "maincpu",
            total_size: total,
            fill_byte: 0,
            entries,
        }]));
        Box::leak(Box::new(RomSetDesc {
            shortname,
            parent,
            bios: None,
            description: shortname,
            year: "1990",
            manufacturer: "Test",
            driver_id: "test",
            screen: ScreenSpec {
                width: 320,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions,
        }))
    }

    /// A parent with a shared ROM and its own program, and a clone with another program.
    fn family() -> [&'static RomSetDesc; 2] {
        let parent = set("game", None, vec![rom("prog.1", b"PAR1", 0), rom("gfx.2", b"GFX2", 4)]);
        let clone =
            set("gamej", Some("game"), vec![rom("progj.1", b"JAP1", 0), rom("gfx.2", b"GFX2", 4)]);
        [parent, clone]
    }

    fn load(
        zip: &[u8],
        label: &str,
        sets: &[&'static RomSetDesc],
        source: &dyn RomSource,
    ) -> Result<(LoadedRomSet, RomIdentity), String> {
        load_best(zip, Some(label), &Catalog::of_sets(sets), source)
    }

    #[test]
    fn the_contents_decide_and_the_name_only_breaks_ties() {
        let sets = family();
        // A non-merged clone, renamed: the clone, not the parent it shares a ROM with.
        let zip = build_stored_zip(&[("progj.1", b"JAP1"), ("gfx.2", b"GFX2")]);
        let (set, id) = load(&zip, "renamed.zip", &sets, &EmptyRomSource).unwrap();
        assert_eq!((set.desc.shortname, id.shortname.as_str()), ("gamej", "gamej"));
        // Named for the parent but holding the clone: the clone.
        assert_eq!(load(&zip, "game.zip", &sets, &EmptyRomSource).unwrap().1.shortname, "gamej");
        // A merged archive holds both: the name chooses, then the parent.
        let merged = build_stored_zip(&[
            ("prog.1", b"PAR1"),
            ("gfx.2", b"GFX2"),
            ("gamej/progj.1", b"JAP1"),
        ]);
        assert_eq!(
            load(&merged, "gamej.zip", &sets, &EmptyRomSource).unwrap().1.shortname,
            "gamej"
        );
        assert_eq!(load(&merged, "game.zip", &sets, &EmptyRomSource).unwrap().1.shortname, "game");
        assert_eq!(load(&merged, "x.zip", &sets, &EmptyRomSource).unwrap().1.shortname, "game");
    }

    #[test]
    fn split_merged_and_non_merged_sets_load_in_any_mix_from_mounted_archives() {
        let sets = family();
        let split_clone = build_stored_zip(&[("progj.1", b"JAP1")]);
        let parent = build_stored_zip(&[("prog.1", b"PAR1"), ("gfx.2", b"GFX2")]);
        let merged = build_stored_zip(&[
            ("prog.1", b"PAR1"),
            ("gfx.2", b"GFX2"),
            ("gamej/progj.1", b"JAP1"),
        ]);

        // A split clone next to its split parent, both mounted in memory as a web page does.
        let mut mounts = MemoryRomSource::new();
        mounts.insert("game.zip", parent.clone());
        let (set, _) = load(&split_clone, "gamej.zip", &sets, &mounts).unwrap();
        assert_eq!(set.region("maincpu").unwrap(), b"JAP1GFX2");
        assert!(set.borrowed().is_empty(), "the parent's archive is family");

        // A split clone next to a merged parent.
        let mut mounts = MemoryRomSource::new();
        mounts.insert("game.zip", merged.clone());
        let (set, _) = load(&split_clone, "gamej.zip", &sets, &mounts).unwrap();
        assert_eq!(set.region("maincpu").unwrap(), b"JAP1GFX2");

        // A clone archive that holds nothing of its own: the merged parent has its ROMs.
        let empty_clone = build_stored_zip(&[("readme.txt", b"hi")]);
        let (set, id) = load(&empty_clone, "gamej.zip", &sets, &mounts).unwrap();
        assert_eq!(
            (id.shortname.as_str(), set.region("maincpu").unwrap()),
            ("gamej", &b"JAP1GFX2"[..])
        );

        // The merged parent alone loads either game by name, and a non-merged clone alone.
        let (set, _) = load(&merged, "game.zip", &sets, &EmptyRomSource).unwrap();
        assert_eq!(set.region("maincpu").unwrap(), b"PAR1GFX2");
        let non_merged = build_stored_zip(&[("progj.1", b"JAP1"), ("gfx.2", b"GFX2")]);
        assert!(load(&non_merged, "gamej.zip", &sets, &EmptyRomSource).is_ok());
    }

    #[test]
    fn a_rom_is_found_in_any_archive_of_the_folder() {
        let sets = family();
        // The parent's archive has another name (as an older version called it).
        let split_clone = build_stored_zip(&[("progj.1", b"JAP1")]);
        let mut folder = MemoryRomSource::new();
        folder.insert("game_old.zip", build_stored_zip(&[("prog.1", b"PAR1"), ("gfx.2", b"GFX2")]));
        let (set, id) = load(&split_clone, "gamej.zip", &sets, &folder).unwrap();
        assert_eq!(id.shortname, "gamej");
        assert_eq!(set.region("maincpu").unwrap(), b"JAP1GFX2");
        assert_eq!(set.borrowed(), ["game_old.zip"]);
        // Without a folder to look through, it is missing.
        let err = load(&split_clone, "gamej.zip", &sets, &EmptyRomSource).unwrap_err();
        assert!(err.contains("gfx.2"), "{err}");
    }

    #[test]
    fn another_game_that_shares_a_chip_is_not_launched_as_this_one() {
        let sets = family();
        // Its own program, and the shared graphics ROM; the folder has the parent.
        let other = build_stored_zip(&[("other.1", b"OTH1"), ("gfx.2", b"GFX2")]);
        let mut folder = MemoryRomSource::new();
        folder.insert("game.zip", build_stored_zip(&[("prog.1", b"PAR1"), ("gfx.2", b"GFX2")]));
        let err = load(&other, "other.zip", &sets, &folder).unwrap_err();
        assert!(
            err.starts_with("unsupported arcade ROM set") || err.contains("cannot load"),
            "{err}"
        );
    }

    #[test]
    fn a_modified_game_is_shown_by_its_exact_bytes_and_plays_with_its_own_changed_roms() {
        let set = set(
            "game",
            None,
            vec![
                rom("g_36.12f", b"PRG1", 0),
                rom("g_37.13f", b"PRG2", 4),
                rom("gfx.5a", b"GFXGFXGFXGFX", 8),
            ],
        );
        let sets = [set];
        // The folder has the original: the hack's own ROMs are used all the same.
        let mut folder = MemoryRomSource::new();
        folder.insert(
            "game.zip",
            build_stored_zip(&[
                ("g_36.12f", b"PRG1"),
                ("g_37.13f", b"PRG2"),
                ("gfx.5a", b"GFXGFXGFXGFX"),
            ]),
        );
        // One changed ROM has the set's name for it, the other only the chip's place.
        let hack = build_stored_zip(&[
            ("hack_36.12f", b"HCK1"),
            ("g_37.13f", b"HCK2"),
            ("gfx.5a", b"GFXGFXGFXGFX"),
        ]);
        let (set, id) = load(&hack, "hack.zip", &sets, &folder).unwrap();
        assert_eq!(id.shortname, "game");
        assert_eq!(set.region("maincpu").unwrap(), b"HCK1HCK2GFXGFXGFXGFX");
        assert_eq!(set.modified(), Some("a modified version of game: 2 ROMs differ"));
        assert!(set.borrowed().is_empty(), "{:?}", set.borrowed());
        assert_eq!(set.warnings().len(), 3, "{:?}", set.warnings());

        // Less than half of the bytes are the set's: names and places alone show nothing.
        let other = build_stored_zip(&[
            ("x_36.12f", b"PRG1"),
            ("g_37.13f", b"HCK2"),
            ("gfx.5a", b"XXXXXXXXXXXX"),
        ]);
        assert!(load(&other, "other.zip", &sets, &folder).is_err());
        // A changed ROM that cannot be told from the rest is not guessed.
        let unclear = build_stored_zip(&[
            ("a.12f", b"HCK1"),
            ("b.12f", b"HCK3"),
            ("g_37.13f", b"HCK2"),
            ("gfx.5a", b"GFXGFXGFXGFX"),
        ]);
        assert!(load(&unclear, "unclear.zip", &sets, &EmptyRomSource).is_err());
    }

    #[test]
    fn common_file_names_and_shared_chips_do_not_make_an_archive_another_game() {
        let sets = [
            set("game", None, vec![rom("1.bin", b"AAA1", 0), rom("2.bin", b"AAA2", 4)]),
            set("other", None, vec![rom("1.bin", b"BBB1", 0), rom("snd", b"SND1", 4)]),
            set("third", None, vec![rom("9.bin", b"CCC1", 0), rom("snd", b"SND1", 4)]),
        ];
        // The same names, other contents: not this game, though named for it they would load.
        let names = build_stored_zip(&[("1.bin", b"ZZZ1"), ("2.bin", b"ZZZ2")]);
        let err = load(&names, "unknown.zip", &sets, &EmptyRomSource).unwrap_err();
        assert!(err.starts_with("unsupported"), "{err}");
        assert_eq!(load(&names, "game.zip", &sets, &EmptyRomSource).unwrap().0.warnings().len(), 2);
        // An archive of one shared chip is no game, even when the folder completes one.
        let mut folder = MemoryRomSource::new();
        folder.insert("other.zip", build_stored_zip(&[("1.bin", b"BBB1"), ("snd", b"SND1")]));
        let chip = build_stored_zip(&[("snd", b"SND1")]);
        let err = load(&chip, "soundchip.zip", &sets, &folder).unwrap_err();
        assert!(err.starts_with("unsupported"), "{err}");
    }

    #[test]
    fn a_different_dump_of_a_rom_loads_with_a_warning() {
        let sets = family();
        let zip = build_stored_zip(&[("prog.1", b"PAR9"), ("gfx.2", b"GFX2")]);
        let (set, id) = load(&zip, "game.zip", &sets, &EmptyRomSource).unwrap();
        assert_eq!(id.shortname, "game");
        assert_eq!(set.region("maincpu").unwrap(), b"PAR9GFX2");
        assert_eq!(set.warnings().len(), 1);
        assert!(set.warnings()[0].contains("prog.1"), "{:?}", set.warnings());
        // A larger copy (an overdump) whose first part is the listed dump loads as it.
        let over = build_stored_zip(&[("prog.1", b"PAR1PAR1"), ("gfx.2", b"GFX2")]);
        let (set, _) = load(&over, "game.zip", &sets, &EmptyRomSource).unwrap();
        assert_eq!((set.region("maincpu").unwrap(), set.warnings().len()), (&b"PAR1GFX2"[..], 0));
        let over = build_stored_zip(&[("prog.1", b"PAR9PAR1"), ("gfx.2", b"GFX2")]);
        let (set, _) = load(&over, "game.zip", &sets, &EmptyRomSource).unwrap();
        assert_eq!((set.region("maincpu").unwrap(), set.warnings().len()), (&b"PAR9GFX2"[..], 1));
        // A smaller file of the right name is not the ROM.
        let short = build_stored_zip(&[("prog.1", b"PA"), ("gfx.2", b"GFX2")]);
        assert!(load(&short, "game.zip", &sets, &EmptyRomSource).is_err());
    }

    #[test]
    fn a_rom_found_nowhere_refuses_and_names_the_files_and_the_set() {
        let sets = family();
        let zip = build_stored_zip(&[("gfx.2", b"GFX2")]);
        let err = load(&zip, "game.zip", &sets, &EmptyRomSource).unwrap_err();
        assert!(err.contains("cannot load 'game.zip'"), "{err}");
        assert!(err.contains("set 'game'"), "{err}");
        assert!(err.contains(&format!("prog.1 (CRC {:08x}, 4 bytes)", crc32(b"PAR1"))), "{err}");
    }

    #[test]
    fn a_revision_plays_on_its_base_set_with_its_own_roms() {
        let sets = family();
        static SWAPS: [RomSwap; 1] = [RomSwap {
            base_name: "prog.1",
            base_crc32: 0,
            name: "progb.1",
            crc32: 0,
            no_dump: false,
        }];
        let swaps: &'static [RomSwap] = Box::leak(Box::new([RomSwap {
            base_crc32: crc32(b"PAR1"),
            crc32: crc32(b"REVB"),
            ..SWAPS[0]
        }]));
        let revisions = [Revision {
            shortname: "gameb",
            parent: "game",
            base: "game",
            description: "Game (rev B)",
            year: "1991",
            manufacturer: "Test",
            swaps,
        }];
        let catalog = Catalog { sets: &sets, revisions: &revisions, listed: &[] };
        let zip = build_stored_zip(&[("progb.1", b"REVB")]);
        let mut folder = MemoryRomSource::new();
        folder.insert("game.zip", build_stored_zip(&[("prog.1", b"PAR1"), ("gfx.2", b"GFX2")]));
        let (set, id) = load_best(&zip, Some("gameb.zip"), &catalog, &folder).unwrap();
        assert_eq!((id.shortname.as_str(), id.parent.as_str()), ("gameb", "game"));
        assert_eq!((set.desc.shortname, set.desc.description), ("game", "Game (rev B)"));
        assert_eq!(set.region("maincpu").unwrap(), b"REVBGFX2");
    }

    #[test]
    fn a_listed_crc_finds_a_rom_whose_manifest_entry_has_none() {
        let parent = set("game", None, vec![rom("prog.1", b"PAR1", 0)]);
        let mut unchecked = rom("prog.j", b"PAR1", 0);
        unchecked.crc32 = 0;
        let clone = set("gamej", Some("game"), vec![unchecked]);
        let sets = [parent, clone];
        let listed = [ListedCrc { set: "gamej", name: "prog.j", size: 4, crc32: crc32(b"PAR1") }];
        let catalog = Catalog { sets: &sets, revisions: &[], listed: &listed };
        let zip = build_stored_zip(&[("readme.txt", b"split clone with nothing of its own")]);
        let mut folder = MemoryRomSource::new();
        folder.insert("game.zip", build_stored_zip(&[("prog.1", b"PAR1")]));
        let (set, id) = load_best(&zip, Some("gamej.zip"), &catalog, &folder).unwrap();
        assert_eq!(
            (id.shortname.as_str(), set.region("maincpu").unwrap()),
            ("gamej", &b"PAR1"[..])
        );
    }
}
