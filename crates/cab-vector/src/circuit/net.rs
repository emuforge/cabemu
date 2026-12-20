//! Reads a netlist and puts its circuit together.

use std::collections::BTreeMap;

use super::expr::Expr;
use super::island::{Bend, Island, Law, OpAmp, Parts, VT};
use super::logic::{Clock, Gate, Kind, Logic, Pace};
use super::{Bias, Circuit, Closer, Driver, Formula, Quick, Random, Rest, Sense, Stage, Timer};

/// A pin that is always low, and one that is always high.
const LOW: usize = usize::MAX - 1;
const HIGH: usize = usize::MAX;

/// What a chip's logic pins do to the nets they are on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Ttl,
    /// TTL whose outputs only pull down.
    Open,
    Cmos,
    /// A noise source, which swings from one supply to the other.
    Noise,
    /// 7414.
    Schmitt,
    /// A 555's output.
    Timer,
}

/// A chip's logic, with its pins.
struct Chip {
    kind: Kind,
    ins: Vec<usize>,
    outs: Vec<usize>,
    family: Family,
    /// Its supply and ground pins.
    power: (usize, usize),
}

/// A switch, its conductance and the pin that closes it at this level.
struct Tie {
    a: usize,
    b: usize,
    g: f64,
    by: By,
}

enum By {
    Pin(usize, bool, Family, (usize, usize)),
    Gate(usize),
    Timer(usize),
}

struct TimerPins {
    ground: usize,
    trigger: usize,
    out: usize,
    reset: usize,
    control: usize,
    threshold: usize,
    supply: usize,
}

struct AmpPins {
    plus: usize,
    minus: usize,
    out: usize,
    supply: usize,
    ground: usize,
    /// Which one of which chip.
    name: String,
}

struct OtaPins {
    plus: usize,
    minus: usize,
    bias: usize,
    out: usize,
    ground: usize,
}

#[derive(Default)]
struct Netlist {
    names: BTreeMap<String, usize>,
    joined: Vec<usize>,
    resistors: Vec<(usize, usize, f64)>,
    caps: Vec<(usize, usize, f64)>,
    bends: Vec<Bend>,
    /// The bends whose current goes into each collector.
    amps: Vec<AmpPins>,
    otas: Vec<OtaPins>,
    ties: Vec<Tie>,
    timers: Vec<TimerPins>,
    chips: Vec<Chip>,
    /// Name, frequency, curve.
    clocks: Vec<(Pace, usize, (usize, usize), Family)>,
    formulas: Vec<(Expr, Vec<usize>, usize)>,
    volts: Vec<(usize, f64)>,
    logic: Vec<(String, usize, bool, usize)>,
    voltages: Vec<(String, usize)>,
    randoms: Vec<(usize, usize, f64, f64)>,
    proms: Vec<String>,
    params: BTreeMap<String, String>,
    probes: Vec<usize>,
    /// The names of the clocks, in order; and which rest, for how long after what.
    clocked: Vec<String>,
    rests: Vec<(String, f64, Vec<String>)>,
}

fn number(s: Option<&&str>) -> Result<f64, String> {
    s.and_then(|s| s.parse().ok()).ok_or_else(|| format!("number {s:?}"))
}

/// Pins of the parts in chips of equal gates: inputs, then the output.
const PAIRS: [&[usize]; 4] = [&[1, 2, 3], &[4, 5, 6], &[9, 10, 8], &[12, 13, 11]];
const PAIRS_02: [&[usize]; 4] = [&[2, 3, 1], &[5, 6, 4], &[8, 9, 10], &[11, 12, 13]];
const PAIRS_4011: [&[usize]; 4] = [&[1, 2, 3], &[5, 6, 4], &[8, 9, 10], &[12, 13, 11]];
const SIX: [&[usize]; 6] = [&[1, 2], &[3, 4], &[5, 6], &[9, 8], &[11, 10], &[13, 12]];
const FOURS: [&[usize]; 2] = [&[1, 2, 4, 5, 6], &[9, 10, 12, 13, 8]];

impl Netlist {
    fn pin(&mut self, name: &str) -> usize {
        // A source's only output can go by the part's name.
        let name = name.strip_suffix(".Q").unwrap_or(name);
        let next = self.joined.len();
        let at = *self.names.entry(name.to_string()).or_insert(next);
        if at == next {
            self.joined.push(next);
        }
        at
    }

    fn fresh(&mut self) -> usize {
        self.joined.push(self.joined.len());
        self.joined.len() - 1
    }

    fn root(&self, mut n: usize) -> usize {
        while self.joined[n] != n {
            n = self.joined[n];
        }
        n
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.joined[a.max(b)] = a.min(b);
    }

    fn transistor(&mut self, [b, c, e]: [usize; 3], npn: bool, is: f64, gain: (f64, f64)) {
        // Ebers and Moll's two junctions, with the currents that each sends through the others.
        let s = if npn { 1.0 } else { -1.0 };
        let on = |p: usize, n: usize| if npn { (p, n) } else { (n, p) };
        let law = Law::Junction { is, vt: VT };
        let (f, r) = (1.0 / gain.0, 1.0 / gain.1);
        self.bends.push(Bend {
            law,
            on: on(b, e),
            into: vec![(c, -s), (b, -s * f), (e, s * (1.0 + f))],
        });
        self.bends.push(Bend {
            law,
            on: on(b, c),
            into: vec![(e, -s), (b, -s * r), (c, s * (1.0 + r))],
        });
    }

    fn part(&mut self, line: &str) -> Result<(), String> {
        let w: Vec<&str> = line.split_whitespace().collect();
        let Some(name) = w.get(1) else { return Err("nothing named".into()) };
        let pin = |n: &mut Self, p: &str| n.pin(&format!("{name}.{p}"));
        match w[0] {
            "net" => {
                let first = self.pin(name);
                for p in &w[2..] {
                    let p = self.pin(p);
                    self.join(first, p);
                }
            }
            "alias" => {
                let (a, b) = (self.pin(name), self.pin(w.get(2).unwrap_or(&"GND")));
                self.join(a, b);
            }
            "res" | "cap" => {
                let (a, b) = (pin(self, "1"), pin(self, "2"));
                let v = number(w.get(2))?;
                if w[0] == "res" {
                    self.resistors.push((a, b, 1.0 / v));
                } else {
                    self.caps.push((a, b, v));
                }
            }
            "pot" => {
                let p = [pin(self, "1"), pin(self, "2"), pin(self, "3")];
                let half = number(w.get(2))? / 2.0;
                self.resistors.push((p[0], p[1], 1.0 / half));
                self.resistors.push((p[1], p[2], 1.0 / half));
            }
            "diode" | "zener" => {
                let (a, k) = (pin(self, "A"), pin(self, "K"));
                let (is, n, over) = match *w.get(2).unwrap_or(&"") {
                    "1N914" => (2.52e-9, 1.752, 0.0),
                    "1N4002" => (65.4e-12, 1.36, 0.0),
                    "1N5231" => (1e-15, 1.0, 5.1),
                    "1N5236B" => (27.5e-12, 1.1, 7.5),
                    "1N5240" | "1N5240B" => (14.4e-12, 1.1, 10.0),
                    d => return Err(format!("diode {d}")),
                };
                let law = Law::Junction { is, vt: n * VT };
                self.bends.push(Bend { law, on: (a, k), into: vec![(a, -1.0), (k, 1.0)] });
                if over > 0.0 {
                    // Past its voltage it conducts the other way: about 1 mA there, e times more
                    // with each 78 mV.
                    let vt = 3.0 * VT;
                    let law = Law::Junction { is: 1e-3 * super::math::exp(-over / vt), vt };
                    self.bends.push(Bend { law, on: (k, a), into: vec![(k, -1.0), (a, 1.0)] });
                }
            }
            "bjt" => {
                let p = [pin(self, "B"), pin(self, "C"), pin(self, "E")];
                let (npn, is, gain) = match *w.get(2).unwrap_or(&"") {
                    "2N3904" => (true, 1e-14, (300.0, 4.0)),
                    "2N3906" => (false, 1.41e-15, (180.0, 5.0)),
                    "2N4401" => (true, 26e-15, (200.0, 1.0)),
                    "2N4403" => (false, 650e-18, (200.0, 3.6)),
                    b => return Err(format!("transistor {b}")),
                };
                self.transistor(p, npn, is, gain);
            }
            "fet" => {
                let p = [pin(self, "D"), pin(self, "S"), pin(self, "G")];
                self.ties.push(Tie { a: p[0], b: p[1], g: 1.0 / 80.0, by: By::Gate(p[2]) });
            }
            "volts" => {
                let p = self.pin(name);
                self.volts.push((p, number(w.get(2))?));
            }
            "input" => {
                let p = self.pin(name);
                self.voltages.push(((*name).to_string(), p));
            }
            "logic" => {
                let (p, v) = (self.pin(name), pin(self, "VCC"));
                let on = number(w.get(2))? != 0.0;
                self.logic.push(((*name).to_string(), p, on, v));
            }
            "clock" | "varclock" => {
                let out = self.pin(name);
                let power = (pin(self, "VCC"), pin(self, "GND"));
                let pace = if w[0] == "clock" {
                    Pace::Fixed(0.5 / number(w.get(2))?)
                } else {
                    let e = Expr::parse(w.get(2).unwrap_or(&""))?;
                    let args = (0..e.inputs()).map(|i| pin(self, &format!("A{i}"))).collect();
                    Pace::Curve(e, args, 0.02, true)
                };
                self.clocked.push((*name).to_string());
                self.clocks.push((pace, out, power, Family::Ttl));
            }
            "func" => {
                let out = self.pin(name);
                let e = Expr::parse(w.get(2).unwrap_or(&""))?;
                let args = (0..e.inputs()).map(|i| pin(self, &format!("A{i}"))).collect();
                self.formulas.push((e, args, out));
            }
            "noise" => {
                let (out, by) = (pin(self, "2"), pin(self, "I"));
                let sigma = number(w.get(3))?;
                let even = if w[2] == "MT_U" { sigma * 3f64.sqrt() } else { 0.0 };
                self.randoms.push((out, by, even, sigma));
            }
            "probe" => {
                let p = self.pin(name);
                self.probes.push(p);
            }
            // A clock that nothing is heard of so many seconds after these signals went high (low with
            // a minus), until one changes; a change of one with a wave it still passes on.
            "rest" => {
                let inputs = w[3..].iter().map(|i| (*i).to_string()).collect();
                self.rests.push(((*name).to_string(), number(w.get(2))?, inputs));
            }
            "param" => {
                self.params.insert((*name).to_string(), w[2..].join(" "));
            }
            "chip" => self.chip(name, w.get(2).unwrap_or(&""))?,
            p => return Err(format!("part {p}")),
        }
        Ok(())
    }

    fn chip(&mut self, name: &str, kind: &str) -> Result<(), String> {
        let mut p: Vec<usize> = vec![0];
        for i in 1..=20 {
            // Pins past the chip's own are never joined to anything.
            p.push(self.pin(&format!("{name}.{i}")));
        }
        let mut gates = |kind: &Kind, parts: &[&[usize]], family, power: (usize, usize)| {
            for part in parts {
                let (out, ins) = part.split_last().unwrap_or((&0, &[]));
                self.chips.push(Chip {
                    kind: kind.clone(),
                    ins: ins.iter().map(|i| p[*i]).collect(),
                    outs: vec![p[*out]],
                    family,
                    power: (p[power.0], p[power.1]),
                });
            }
        };
        let (ttl, small) = (Family::Ttl, (14, 7));
        match kind {
            "7400" => gates(&Kind::And(true), &PAIRS, ttl, small),
            "7402" => gates(&Kind::Or(true), &PAIRS_02, ttl, small),
            "7404" => gates(&Kind::Not, &SIX, ttl, small),
            "7406" => gates(&Kind::Not, &SIX, Family::Open, small),
            "7407" => gates(&Kind::Buffer, &SIX, Family::Open, small),
            "7408" => gates(&Kind::And(false), &PAIRS, ttl, small),
            "7414" => gates(&Kind::Not, &SIX, Family::Schmitt, small),
            "7421" => gates(&Kind::And(false), &FOURS, ttl, small),
            "7486" => gates(&Kind::Xor, &PAIRS, ttl, small),
            "CD4011" => gates(&Kind::And(true), &PAIRS_4011, Family::Cmos, small),
            "CD4069" => gates(&Kind::Not, &SIX, Family::Cmos, small),
            _ => return self.other_chip(kind, name, &p),
        }
        Ok(())
    }

    fn other_chip(&mut self, kind: &str, name: &str, p: &[usize]) -> Result<(), String> {
        let at = |i: &usize| match *i {
            0 => HIGH,
            i => p[i],
        };
        let mut logic = |kind: Kind, ins: &[usize], outs: &[usize], power: (usize, usize)| {
            self.chips.push(Chip {
                kind,
                ins: ins.iter().map(at).collect(),
                outs: outs.iter().map(|i| p[*i]).collect(),
                family: Family::Ttl,
                power: (p[power.0], p[power.1]),
            });
        };
        let (small, large) = ((14, 7), (16, 8));
        match kind {
            "7474" => {
                logic(Kind::D, &[1, 2, 3, 4], &[5, 6], small);
                logic(Kind::D, &[13, 12, 11, 10], &[9, 8], small);
            }
            "7475" => {
                for (d, e, q, not) in
                    [(2, 13, 16, 1), (3, 13, 15, 14), (6, 4, 10, 11), (7, 4, 9, 8)]
                {
                    logic(Kind::Latch, &[d, e], &[q, not], (5, 12));
                }
            }
            "74107" => {
                logic(Kind::Jk, &[1, 4, 12, 13, 0], &[3, 2], small);
                logic(Kind::Jk, &[8, 11, 9, 10, 0], &[5, 6], small);
            }
            "74113" | "74113A" => {
                logic(Kind::Jk, &[3, 2, 1, 0, 4], &[5, 6], small);
                logic(Kind::Jk, &[11, 12, 13, 0, 10], &[9, 8], small);
            }
            "74163" => {
                logic(Kind::Count163, &[1, 2, 3, 4, 5, 6, 7, 10, 9], &[14, 13, 12, 11, 15], large)
            }
            "74164" => logic(Kind::Shift164, &[1, 2, 8, 9], &[3, 4, 5, 6, 10, 11, 12, 13], small),
            "74377" => {
                for (d, q) in
                    [(3, 2), (4, 5), (7, 6), (8, 9), (13, 12), (14, 15), (17, 16), (18, 19)]
                {
                    logic(Kind::Store, &[1, d, 11], &[q], (20, 10));
                }
            }
            "74393" => {
                logic(Kind::Ripple(4), &[1, 2], &[3, 4, 5, 6], small);
                logic(Kind::Ripple(4), &[13, 12], &[11, 10, 9, 8], small);
            }
            "9334" => {
                logic(Kind::Address, &[1, 2, 3, 13, 14, 15], &[4, 5, 6, 7, 9, 10, 11, 12], large);
            }
            "PROM_74S287" => {
                let rom = self.params.get(&format!("{name}.A.ROM")).cloned();
                let rom = rom.ok_or_else(|| format!("{name} names no ROM"))?;
                let n = self.proms.iter().position(|r| *r == rom).unwrap_or_else(|| {
                    self.proms.push(rom);
                    self.proms.len() - 1
                });
                // Its outputs are cut off while either enable is high.
                let power = (p[16], p[8]);
                let on = self.fresh();
                let chip = |kind, ins, outs| Chip { kind, ins, outs, family: Family::Ttl, power };
                self.chips.push(chip(Kind::Or(true), vec![p[13], p[14]], vec![on]));
                let inside: Vec<usize> = (0..4).map(|_| self.fresh()).collect();
                let ins = [5, 6, 7, 4, 3, 2, 1, 15].iter().map(at).collect();
                self.chips.push(chip(Kind::Prom(n as u8), ins, inside.clone()));
                for (a, y) in inside.into_iter().zip([12, 11, 10, 9]) {
                    let by = By::Pin(on, true, Family::Ttl, power);
                    self.ties.push(Tie { a, b: p[y], g: 1.0 / 50.0, by });
                }
            }
            "CD4017" => {
                logic(Kind::Decade, &[14, 13, 15], &[3, 2, 4, 7, 10, 1, 5, 6, 9, 11, 12], large);
                self.last_is_cmos();
            }
            "CD4024" => {
                logic(Kind::Ripple(7), &[1, 2], &[12, 11, 9, 6, 5, 4, 3], small);
                self.last_is_cmos();
            }
            "MM5837" => {
                let hz = self.params.get(&format!("{name}.FREQ")).and_then(|f| f.parse().ok());
                // Its register's last stage low gives the supply at pin 4.
                let pace = Pace::Noise(hz.unwrap_or(48_000.0));
                self.clocked.push(name.to_string());
                self.clocks.push((pace, p[3], (p[1], p[4]), Family::Noise));
            }
            "74123" | "74121" => self.one_shot(kind, p),
            "74125" => {
                for (off, a, y) in [(1, 2, 3), (4, 5, 6), (10, 9, 8), (13, 12, 11)] {
                    let inside = self.fresh();
                    self.chips.push(Chip {
                        kind: Kind::Buffer,
                        ins: vec![p[a]],
                        outs: vec![inside],
                        family: Family::Ttl,
                        power: (p[14], p[7]),
                    });
                    let by = By::Pin(p[off], false, Family::Ttl, (p[14], p[7]));
                    self.ties.push(Tie { a: inside, b: p[y], g: 1.0 / 130.0, by });
                }
            }
            "TL182" => {
                for (s, d, c) in [(1, 2, 5), (14, 13, 10)] {
                    let by = By::Pin(p[c], false, Family::Ttl, (p[7], p[8]));
                    self.ties.push(Tie { a: p[s], b: p[d], g: 1.0 / 270.0, by });
                }
            }
            "NE555" => self.timer([1, 2, 3, 4, 5, 6, 7, 8].map(|i| p[i])),
            "NE556" => {
                self.timer([7, 6, 5, 4, 3, 2, 1, 14].map(|i| p[i]));
                self.timer([7, 8, 9, 10, 11, 12, 13, 14].map(|i| p[i]));
            }
            "TL081" | "TL082" | "TL084" => {
                let (parts, supply): (&[[usize; 3]], _) = match kind {
                    "TL081" => (&[[3, 2, 6]], (7, 4)),
                    "TL082" => (&[[3, 2, 1], [5, 6, 7]], (8, 4)),
                    _ => (&[[3, 2, 1], [5, 6, 7], [10, 9, 8], [12, 13, 14]], (4, 11)),
                };
                for ([plus, minus, out], part) in parts.iter().zip('A'..) {
                    self.amps.push(AmpPins {
                        plus: p[*plus],
                        minus: p[*minus],
                        out: p[*out],
                        supply: p[supply.0],
                        ground: p[supply.1],
                        name: format!("{name}.{part}"),
                    });
                }
            }
            "CA3080" => self.otas.push(OtaPins {
                plus: p[3],
                minus: p[2],
                bias: p[5],
                out: p[6],
                ground: p[4],
            }),
            "LM3900" => {
                // Norton amplifiers: each input is a junction to ground, the current into one is
                // taken out of the other, and what is left there moves the output.
                let middle = self.fresh();
                self.volts.push((middle, 0.5));
                for [plus, minus, out] in [[1, 6, 5], [2, 3, 4], [13, 8, 9], [12, 11, 10]] {
                    let (plus, minus) = (p[plus], p[minus]);
                    let law = Law::Junction { is: 6e-15, vt: VT };
                    let into = vec![(plus, -1.0), (minus, -1.0)];
                    self.bends.push(Bend { law, on: (plus, p[7]), into });
                    self.bends.push(Bend { law, on: (minus, p[7]), into: vec![(minus, -1.0)] });
                    let (supply, ground) = (p[14], p[7]);
                    let name = name.to_string();
                    self.amps.push(AmpPins {
                        plus: middle,
                        minus,
                        out: p[out],
                        supply,
                        ground,
                        name,
                    });
                }
            }
            "DARLINGTON" => {
                let [b, c, e] = ["B", "C", "E"].map(|x| self.pin(&format!("{name}.{x}")));
                let mid = self.fresh();
                self.transistor([b, c, mid], true, 1e-15, (100.0, 1.0));
                self.transistor([mid, c, e], true, 1e-15, (100.0, 1.0));
            }
            _ => return Err(format!("chip {kind}")),
        }
        Ok(())
    }

    fn last_is_cmos(&mut self) {
        if let Some(c) = self.chips.last_mut() {
            c.family = Family::Cmos;
        }
    }

    fn timer(
        &mut self,
        [ground, trigger, out, reset, control, threshold, off, supply]: [usize; 8],
    ) {
        self.resistors.push((supply, control, 1.0 / 5e3));
        self.resistors.push((control, ground, 1.0 / 10e3));
        self.ties.push(Tie { a: off, b: ground, g: 0.1, by: By::Timer(self.timers.len()) });
        self.timers.push(TimerPins { ground, trigger, out, reset, control, threshold, supply });
    }

    fn one_shot(&mut self, kind: &str, p: &[usize]) {
        // Its trigger, then the one-shot itself; the length is found from its resistor and capacitor
        // when the circuit is put together.
        let parts: &[([usize; 3], [usize; 2])] = if kind == "74123" {
            &[([1, 2, 3], [13, 4]), ([9, 10, 11], [5, 12])]
        } else {
            &[([3, 4, 5], [6, 1])]
        };
        let power = if kind == "74123" { (p[16], p[8]) } else { (p[14], p[7]) };
        for (i, q) in parts {
            let (mid, not) = (self.fresh(), self.fresh());
            let chip = |kind, ins, outs| Chip { kind, ins, outs, family: Family::Ttl, power };
            let clear = if kind == "74123" {
                self.chips.push(chip(Kind::Not, vec![p[i[0]]], vec![not]));
                self.chips.push(chip(Kind::And(false), vec![not, p[i[1]], p[i[2]]], vec![mid]));
                p[i[2]]
            } else {
                self.chips.push(chip(Kind::And(true), vec![p[i[0]], p[i[1]]], vec![not]));
                self.chips.push(chip(Kind::And(false), vec![not, p[i[2]]], vec![mid]));
                HIGH
            };
            let first = i[0] == 1;
            let (c, rc, k) = match (kind, first) {
                ("74123", true) => (p[14], p[15], 0.4),
                ("74123", _) => (p[6], p[7], 0.4),
                _ => (p[10], p[11], 0.7),
            };
            let shot = Kind::OneShot(k);
            let mut shot = chip(shot, vec![mid, clear], vec![p[q[0]], p[q[1]]]);
            // Read by `lengths`.
            shot.ins.extend([c, rc]);
            self.chips.push(shot);
        }
    }

    /// Gives each one-shot its length in seconds.
    fn lengths(&mut self) {
        for i in 0..self.chips.len() {
            let Kind::OneShot(k) = self.chips[i].kind else { continue };
            let (rc, supply) = (self.root(self.chips[i].ins[3]), self.root(self.chips[i].power.0));
            let on = |a: usize, b: usize| self.root(a) == rc || self.root(b) == rc;
            let farads: f64 = self.caps.iter().filter(|c| on(c.0, c.1)).map(|c| c.2).sum();
            let g: f64 = self
                .resistors
                .iter()
                .filter(|r| on(r.0, r.1) && (self.root(r.0) == supply || self.root(r.1) == supply))
                .map(|r| r.2)
                .sum();
            let ohms = if g > 0.0 { 1.0 / g } else { 1e6 };
            self.chips[i].kind = Kind::OneShot(ohms * farads * k * (1.0 + 700.0 / ohms));
            self.chips[i].ins.truncate(2);
        }
    }
}

/// What a net's voltage comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum From {
    /// The currents into it.
    Parts,
    /// An op amp.
    Amp,
    /// A formula.
    Formula(usize),
    /// Something outside the analog parts.
    Given,
}

/// Puts the circuit in `text` together.
#[allow(clippy::too_many_lines)]
pub fn build(text: &str, rate: f64, proms: &[&[u8]]) -> Result<Circuit, String> {
    let mut n = Netlist::default();
    n.pin("GND");
    // Parameters first: chips ask for theirs.
    for first in [true, false] {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("param") != first {
                continue;
            }
            n.part(line).map_err(|e| format!("{e} in '{line}'"))?;
        }
    }
    n.lengths();
    // From here on every pin is its net.
    let net = |p: usize| if p >= LOW { p } else { n.root(p) };
    let count = n.joined.len();
    let mut fixed: Vec<Option<f64>> = vec![None; count + n.chips.len() * 11 + n.clocks.len()];
    let mut spare = count;
    fixed[net(n.names["GND"])] = Some(0.0);
    for &(p, v) in &n.volts {
        fixed[net(p)] = Some(v);
    }
    let join = |l: &[(usize, usize, f64)]| -> Vec<(usize, usize, f64)> {
        l.iter().map(|&(a, b, v)| (net(a), net(b), v)).filter(|r| r.0 != r.1).collect()
    };
    let mut resistors = join(&n.resistors);
    let caps = join(&n.caps);
    let power = |fixed: &[Option<f64>], p: (usize, usize)| {
        (fixed[net(p.1)].unwrap_or(0.0), fixed[net(p.0)].unwrap_or(5.0))
    };
    // A timer's control pin that only has a capacitor on it stays where its resistors put it.
    for t in &n.timers {
        let c = net(t.control);
        let resting = resistors.iter().filter(|r| r.0 == c || r.1 == c).count() == 2
            && caps
                .iter()
                .all(|k| k.0 != c && k.1 != c || fixed[k.0].is_some() || fixed[k.1].is_some());
        if resting {
            let (low, high) = power(&fixed, (t.supply, t.ground));
            fixed[c] = Some(low + (high - low) * 2.0 / 3.0);
        }
    }
    // The pins that take the amplifiers' bias currents stay a junction above the negative supply.
    let mut biases = Vec::new();
    for o in &n.otas {
        let pin = fixed[net(o.ground)].unwrap_or(0.0) + 0.6;
        let at = net(o.bias);
        fixed[at] = Some(pin);
        let through = resistors
            .iter()
            .filter_map(|&(a, b, g)| match at {
                _ if a == at => Some((b, g)),
                _ if b == at => Some((a, g)),
                _ => None,
            })
            .collect();
        biases.push(Bias { pin, through, meters: Vec::new() });
    }
    let analog = |x: usize, resistors: &[(usize, usize, f64)]| {
        resistors.iter().chain(&caps).any(|r| r.0 == x || r.1 == x)
            || n.bends.iter().any(|b| b.into.iter().any(|i| net(i.0) == x))
            || n.ties.iter().any(|t| net(t.a) == x || net(t.b) == x)
            || n.otas.iter().any(|o| net(o.out) == x)
            || n.amps.iter().any(|o| [o.plus, o.minus, o.out].iter().any(|p| net(*p) == x))
            || n.timers.iter().any(|t| net(t.threshold) == x || net(t.trigger) == x)
    };
    // Signals: one for each logic output, and the two that never change.
    let mut level = vec![false, true];
    let mut digital = vec![None; fixed.len()];
    let mut from = vec![From::Parts; fixed.len()];
    let mut drivers: Vec<Driver> = Vec::new();
    let mut switches: Vec<(usize, usize, f64, Closer)> = Vec::new();
    let mut outputs: Vec<(usize, Family, (usize, usize), bool)> = Vec::new();
    for c in &n.chips {
        for &o in &c.outs {
            outputs.push((o, c.family, c.power, false));
        }
    }
    for (_, out, power, family) in &n.clocks {
        outputs.push((*out, *family, *power, false));
    }
    for &(_, p, on, supply) in &n.logic {
        outputs.push((p, Family::Ttl, (supply, n.names["GND"]), on));
    }
    for t in &n.timers {
        outputs.push((t.out, Family::Timer, (t.supply, t.ground), false));
    }
    let signals: Vec<usize> = (0..outputs.len()).map(|i| level.len() + i).collect();
    level.extend(outputs.iter().map(|o| o.3));
    let mut supplies: BTreeMap<u64, usize> = BTreeMap::new();
    // Outputs that are tied together are low when any is.
    let mut tied: Vec<(Vec<usize>, usize)> = Vec::new();
    for (i, &(out, family, supply, _)) in outputs.iter().enumerate() {
        let x = net(out);
        // MAME ties the outputs of gates that are not used to ground.
        if fixed[x].is_some() {
            continue;
        }
        let others: Vec<usize> =
            (0..outputs.len()).filter(|o| net(outputs[*o].0) == x).map(|o| signals[o]).collect();
        let mut signal = signals[i];
        if others.len() > 1 {
            if others[0] != signal {
                continue;
            }
            signal = level.len();
            level.push(false);
            tied.push((others, signal));
        }
        let (low, high) = power(&fixed, supply);
        // One that only resistors pull up is as good as any other output.
        let pulled = family == Family::Open
            && caps.iter().all(|c| c.0 != x && c.1 != x)
            && resistors
                .iter()
                .all(|r| (r.0 != x || fixed[r.1].is_some()) && (r.1 != x || fixed[r.0].is_some()))
            && n.bends.iter().all(|b| {
                let here = b.into.iter().any(|i| net(i.0) == x);
                !here || b.into.iter().all(|i| net(i.0) == x || fixed[net(i.0)].is_some())
            })
            && n.ties.iter().all(|t| net(t.a) != x && net(t.b) != x)
            && n.amps.iter().all(|a| net(a.plus) != x && net(a.minus) != x)
            && n.otas.iter().all(|o| net(o.plus) != x && net(o.minus) != x)
            && !n.formulas.iter().any(|f| f.1.iter().any(|a| net(*a) == x));
        if pulled {
            digital[x] = Some(signal);
            from[x] = From::Given;
            continue;
        }
        if family == Family::Open && analog(x, &resistors) {
            switches.push((x, 0, 0.1, Closer::Signal(signal, false)));
            // Off, it still leaks: the curves of some oscillators were measured with a capacitor
            // that nothing else charges.
            let rail = *supplies.entry(high.to_bits()).or_insert_with(|| {
                fixed[spare] = Some(high);
                from[spare] = From::Given;
                spare += 1;
                spare - 1
            });
            resistors.push((rail, x, 1e-8));
            continue;
        }
        digital[x] = Some(signal);
        from[x] = From::Given;
        let heard = n.formulas.iter().any(|f| f.1.iter().any(|a| net(*a) == x))
            || n.probes.iter().any(|p| net(*p) == x);
        if !analog(x, &resistors) && !heard {
            continue;
        }
        // A high TTL output only gives current: a resistor to a higher supply pulls it up there.
        let pulls = |at: usize| {
            let on = resistors.iter().filter(|r| r.0 == at || r.1 == at);
            on.filter_map(|r| fixed[if r.0 == at { r.1 } else { r.0 }].map(|v| (r.2, v)))
                .fold((0.0, 0.0), |sum, (g, v)| (sum.0 + g, sum.1 + g * v))
        };
        let (into, times) = pulls(x);
        let pulled_up = if into > 0.0 { times / into } else { 0.0 };
        let (low, high, ohms) = match family {
            Family::Ttl if pulled_up > high - 1.0 => (low + 0.1, pulled_up, 0.0),
            Family::Ttl | Family::Open => (low + 0.1, high - 1.0, 0.0),
            Family::Schmitt => (low + 0.1, 3.5, 0.0),
            Family::Cmos => (low + 0.05, high - 0.05, 384.0),
            Family::Noise => (high, low, 1000.0),
            Family::Timer => (low, high, 0.0),
        };
        let load: f64 = resistors.iter().filter(|r| r.0 == x || r.1 == x).map(|r| r.2).sum();
        let mut driven = x;
        if family == Family::Noise || load * ohms > 0.03 {
            driven = spare;
            spare += 1;
            from[driven] = From::Given;
            from[x] = From::Parts;
            resistors.push((driven, x, 1.0 / ohms));
        }
        drivers.push(Driver { signal, net: driven, low, high });
    }
    for a in &n.amps {
        from[net(a.out)] = From::Amp;
    }
    for (i, f) in n.formulas.iter().enumerate() {
        from[net(f.2)] = From::Formula(i);
    }
    for v in &n.voltages {
        from[net(v.1)] = From::Given;
    }
    for r in &n.randoms {
        from[net(r.0)] = From::Given;
    }
    for (x, v) in fixed.iter().enumerate() {
        if v.is_some() {
            from[x] = From::Given;
        }
    }
    // Logic inputs: a signal, a supply, or an analog voltage that is looked at.
    let mut senses: Vec<Sense> = Vec::new();
    let mut listen = |p: usize, family: Family, supply: (usize, usize), level: &mut Vec<bool>| {
        if p >= LOW {
            return usize::from(p == HIGH);
        }
        let x = net(p);
        if let Some(s) = digital[x] {
            return s;
        }
        let (low, high) = power(&fixed, supply);
        let at = match family {
            Family::Cmos => (low + 0.3 * (high - low), low + 0.7 * (high - low)),
            Family::Schmitt => (0.9, 1.7),
            _ => (0.8, 2.0),
        };
        if let Some(v) = fixed[x] {
            return usize::from(v > at.1);
        }
        if from[x] == From::Parts && !analog(x, &resistors) {
            return 1;
        }
        if let Some(s) = senses.iter().find(|s| s.net == x && s.at == at) {
            return s.signal;
        }
        senses.push(Sense { net: x, signal: level.len(), at });
        level.push(false);
        level.len() - 1
    };
    let mut gates = Vec::new();
    let mut next = signals.iter().copied();
    for c in &n.chips {
        let ins = c.ins.iter().map(|p| listen(*p, c.family, c.power, &mut level)).collect();
        let outs = c.outs.iter().map(|_| next.next().unwrap_or(0)).collect();
        let kind = match c.kind {
            Kind::OneShot(seconds) => Kind::OneShot(seconds * rate),
            ref k => k.clone(),
        };
        gates.push(Gate { kind, ins, outs });
    }
    for (ins, out) in tied {
        gates.push(Gate { kind: Kind::And(false), ins, outs: vec![out] });
    }
    let clocks = n
        .clocks
        .iter()
        .map(|(pace, out, ..)| Clock {
            pace: match pace {
                Pace::Fixed(half) => Pace::Fixed(half * rate),
                Pace::Noise(hz) => Pace::Noise(hz / rate),
                // One that a formula makes a wave of is heard, and no faster than two samples a level. The
                // wave can charge what sets its own pace, so it does not stand still.
                Pace::Curve(e, args, least, _) => {
                    let mut waves =
                        n.formulas.iter().filter(|f| f.1.iter().any(|a| net(*a) == net(*out)));
                    let least = if waves.clone().count() > 0 { 2.0 } else { *least };
                    let stands = !waves.any(|f| analog(net(f.2), &resistors));
                    let args = args.iter().map(|a| net(*a)).collect();
                    Pace::Curve(e.clone(), args, least, stands)
                }
            },
            out: next.next().unwrap_or(0),
        })
        .collect();
    let inputs: Vec<(String, usize)> =
        n.logic.iter().map(|l| (l.0.clone(), next.next().unwrap_or(0))).collect();
    let timers: Vec<Timer> = n
        .timers
        .iter()
        .map(|t| Timer {
            threshold: net(t.threshold),
            trigger: net(t.trigger),
            control: net(t.control),
            reset: listen(t.reset, Family::Ttl, (t.supply, t.ground), &mut level),
            out: next.next().unwrap_or(0),
            was: (0.0, 0.0),
            set: false,
        })
        .collect();
    for t in &n.ties {
        let by = match t.by {
            By::Pin(p, on, family, power) => {
                Closer::Signal(listen(p, family, power, &mut level), on)
            }
            By::Gate(p) => Closer::Above(net(p), fixed[net(t.b)].unwrap_or(0.0) - 1.0),
            By::Timer(i) => Closer::Timer(i),
        };
        switches.push((net(t.a), net(t.b), t.g, by));
    }
    let randoms: Vec<Random> = n
        .randoms
        .iter()
        .enumerate()
        .map(|(i, &(out, by, even, deviation))| Random {
            net: net(out),
            signal: listen(by, Family::Ttl, (by, by), &mut level),
            even,
            deviation,
            seed: 0x2545_F491 + i as u32,
        })
        .collect();
    let amps: Vec<OpAmp> = n
        .amps
        .iter()
        .map(|a| {
            let (low, high) = power(&fixed, (a.supply, a.ground));
            let (plus, minus, out) = (net(a.plus), net(a.minus), net(a.out));
            // An oscillator that its amplifiers' speed starts names their gain-bandwidth, in Hz.
            let model = n.params.get(&format!("{}.MODEL", a.name));
            let pace = model.and_then(|m| m.split_once("UGF=")).map_or(0.0, |(_, v)| {
                let v = v.trim_end_matches(')');
                let (digits, scale) = v.strip_suffix('k').map_or((v, 1.0), |d| (d, 1e3));
                digits.parse::<f64>().unwrap_or(0.0) * scale * std::f64::consts::TAU
            });
            OpAmp { plus, minus, out, range: (low + 0.75, high - 0.75), pace }
        })
        .collect();
    let mut bends: Vec<Bend> = n
        .bends
        .iter()
        .map(|b| Bend {
            law: b.law,
            on: (net(b.on.0), net(b.on.1)),
            into: b.into.iter().map(|i| (net(i.0), i.1)).collect(),
        })
        .collect();
    for (i, o) in n.otas.iter().enumerate() {
        bends.push(Bend {
            law: Law::Ota(i),
            on: (net(o.plus), net(o.minus)),
            into: vec![(net(o.out), 1.0)],
        });
    }
    let formulas: Vec<(Vec<usize>, usize)> =
        n.formulas.iter().map(|f| (f.1.iter().map(|a| net(*a)).collect(), net(f.2))).collect();
    let output = net(*n.names.get("OUTPUT").ok_or("no OUTPUT")?);
    let parts = Analog {
        from: &from,
        fixed: &fixed,
        resistors: &resistors,
        caps: &caps,
        switches: &switches,
        amps: &amps,
        bends: &bends,
        formulas: &formulas,
        drivers: &drivers,
    };
    let mut needed = vec![false; fixed.len()];
    needed[output] = true;
    n.probes.iter().for_each(|p| needed[net(*p)] = true);
    for s in &senses {
        needed[s.net] = true;
    }
    for c in &n.clocks {
        if let Pace::Curve(_, args, ..) = &c.0 {
            args.iter().for_each(|a| needed[net(*a)] = true);
        }
    }
    for t in &timers {
        for x in [t.threshold, t.trigger, t.control] {
            needed[x] = true;
        }
    }
    for s in &switches {
        if let Closer::Above(x, _) = s.3 {
            needed[x] = true;
        }
    }
    // Steps a sample for comparators that swing by themselves; a slow one needs but one.
    let swings = n.params.get("SWINGS").and_then(|s| s.parse().ok()).unwrap_or(4);
    let bias_pins: Vec<usize> = n.otas.iter().map(|o| net(o.bias)).collect();
    let Built { islands, stages, timed, gates: resting, formulas } = parts.islands(
        &mut needed,
        &mut biases,
        &bias_pins,
        &timers,
        (rate, swings),
        &n.formulas,
    )?;
    let mut volts: Vec<f64> = fixed.iter().map(|f| f.unwrap_or(0.0)).collect();
    let mut driven = vec![Vec::new(); level.len()];
    let mut averaged = vec![false; level.len()];
    for (i, d) in drivers.iter().enumerate() {
        driven[d.signal].push(i);
        averaged[d.signal] = true;
    }
    for r in &randoms {
        averaged[r.signal] = true;
    }
    let roms =
        (0..n.proms.len()).map(|i| proms.get(i).map_or_else(Vec::new, |p| p.to_vec())).collect();
    let find = |name: &str| {
        let (name, rests) = name.strip_prefix('-').map_or((name, true), |n| (n, false));
        let input = inputs.iter().find(|i| i.0 == name).map(|i| i.1);
        let signal = input.or_else(|| n.names.get(name).and_then(|p| digital[net(*p)]))?;
        Some((signal, rests))
    };
    let rests = n
        .rests
        .iter()
        .filter_map(|(clock, seconds, names)| {
            let clock = n.clocked.iter().position(|c| c == clock)?;
            let hold = (seconds * rate) as u32;
            let (calls, names): (Vec<_>, Vec<_>) = names.iter().partition(|n| n.starts_with('~'));
            let calls = calls.iter().filter_map(|n| find(&n[1..])).map(|s| s.0).collect();
            let inputs = names.iter().filter_map(|n| find(n)).collect();
            Some(Rest { clock, hold, left: hold, inputs, calls })
        })
        .collect::<Vec<Rest>>();
    for r in &rests {
        r.inputs.iter().for_each(|i| averaged[i.0] = true);
        r.calls.iter().for_each(|i| averaged[*i] = true);
    }
    let logic = Logic::new(level, gates, clocks, averaged, roms, rate);
    for d in &drivers {
        volts[d.net] = if logic.level[d.signal] { d.high } else { d.low };
    }
    Ok(Circuit {
        logic,
        rests,
        listen: {
            let mut l = vec![Vec::new(); volts.len()];
            for (i, island) in islands.iter().enumerate() {
                for n in island.inputs() {
                    l[n].push(i as u32);
                }
            }
            l
        },
        switched: {
            let mut l = vec![Vec::new(); switches.len()];
            for (i, island) in islands.iter().enumerate() {
                for s in &island.parts().switches {
                    l[s.3].push(i as u32);
                }
            }
            l
        },
        awake: vec![true; islands.len()],
        quick: islands
            .iter()
            .zip(&timed)
            .map(|(island, timed)| Quick {
                sleeps: timed.is_empty() && island.can_sleep(),
                still: false,
            })
            .collect(),
        islands,
        stages,
        formulas,
        drivers,
        driven,
        mixed: Vec::new(),
        closed: switches.iter().map(|s| matches!(s.3, Closer::Timer(_))).collect(),
        switches: switches.into_iter().map(|s| s.3).collect(),
        senses,
        timers,
        charge: super::island::Charge::default(),
        timed,
        gates: resting,
        bias: vec![0.0; biases.len()],
        biases,
        randoms,
        volts,
        fixed,
        free: inputs.iter().map(|i| (i.1, 0.0)).collect(),
        inputs,
        voltages: n.voltages.iter().map(|v| (v.0.clone(), net(v.1))).collect(),
        output,
        nets: n.names.iter().map(|(name, p)| (name.clone(), net(*p))).collect(),
    })
}

/// The analog half, by nets.
struct Analog<'a> {
    from: &'a [From],
    fixed: &'a [Option<f64>],
    resistors: &'a [(usize, usize, f64)],
    caps: &'a [(usize, usize, f64)],
    switches: &'a [(usize, usize, f64, Closer)],
    amps: &'a [OpAmp],
    bends: &'a [Bend],
    formulas: &'a [(Vec<usize>, usize)],
    drivers: &'a [Driver],
}

/// The islands, in what order they are worked out, each one's timers, and the amplifiers each is
/// heard through.
#[derive(Default)]
struct Built {
    islands: Vec<Island>,
    stages: Vec<Stage>,
    formulas: Vec<Formula>,
    timed: Vec<Vec<usize>>,
    gates: Vec<Vec<usize>>,
}

impl Analog<'_> {
    /// Splits it into groups of nets that depend on each other, in the order of what follows from
    /// what.
    fn islands(
        &self,
        needed: &mut [bool],
        biases: &mut [Bias],
        bias_pins: &[usize],
        timers: &[Timer],
        (rate, swings): (f64, u32),
        formulas: &[(Expr, Vec<usize>, usize)],
    ) -> Result<Built, String> {
        let nets = self.from.len();
        let free = |x: usize| self.from[x] == From::Parts;
        let given = |x: usize| self.from[x] == From::Given;
        // What each net's voltage goes into; the biases come after the nets.
        let mut goes: Vec<Vec<usize>> = vec![Vec::new(); nets + biases.len()];
        let mut lead = |a: usize, b: usize| {
            if !given(a) && (b >= nets || !given(b)) {
                goes[a].push(b);
            }
        };
        let pairs = self.resistors.iter().chain(self.caps).map(|r| (r.0, r.1));
        for (a, b) in pairs.chain(self.switches.iter().map(|s| (s.0, s.1))) {
            for (a, b) in [(a, b), (b, a)] {
                if free(b) {
                    lead(a, b);
                }
            }
        }
        for a in self.amps {
            lead(a.plus, a.out);
            lead(a.minus, a.out);
        }
        for b in self.bends {
            for &(to, _) in &b.into {
                if free(to) {
                    lead(b.on.0, to);
                    lead(b.on.1, to);
                }
                if let Some(i) = bias_pins.iter().position(|p| *p == to) {
                    lead(b.on.0, nets + i);
                    lead(b.on.1, nets + i);
                }
            }
        }
        for (args, out) in self.formulas {
            args.iter().for_each(|a| lead(*a, *out));
        }
        for s in self.switches {
            if let Closer::Above(gate, _) = s.3 {
                lead(gate, s.0);
                lead(gate, s.1);
            }
        }
        for (i, b) in biases.iter().enumerate() {
            b.through.iter().for_each(|t| lead(t.0, nets + i));
        }
        // A bias goes where its amplifier's current does.
        for b in self.bends {
            if let Law::Ota(i) = b.law {
                goes[nets + i].extend(b.into.iter().map(|t| t.0).filter(|t| free(*t)));
            }
        }
        let groups = groups(&goes);
        let mut group = vec![usize::MAX; nets + biases.len()];
        for (g, members) in groups.iter().enumerate() {
            members.iter().for_each(|m| group[*m] = g);
        }
        let gates = self.heard_through(&groups, &group, &goes, needed, bias_pins.len());
        // Voltages that cross from one group into another.
        for (a, to) in goes.iter().enumerate().take(nets) {
            if to.iter().any(|b| group[*b] != group[a]) {
                needed[a] = true;
            }
        }
        let fixed = |x: usize| self.fixed[x];
        let Built { mut islands, mut stages, mut timed, gates: mut resting, formulas: mut made } =
            Built::default();
        let mut waiting = Vec::new();
        for (g, members) in groups.iter().enumerate() {
            let here = |x: usize| group[x] == g && free(x);
            let own: Vec<usize> =
                members.iter().copied().filter(|m| *m < nets && !given(*m)).collect();
            let bias = members.iter().filter(|m| **m >= nets).map(|m| Stage::Bias(m - nets));
            if own.is_empty() {
                stages.extend(bias);
                continue;
            }
            if let From::Formula(f) = self.from[own[0]] {
                if own.len() > 1 {
                    return Err("a formula that depends on itself".into());
                }
                let args = self.formulas[f].0.clone();
                let swings = args.iter().enumerate().find_map(|(i, a)| {
                    self.drivers.iter().find(|d| d.net == *a).map(|d| (i, d.low, d.high))
                });
                let curve = formulas[f].0.clone();
                stages.push(Stage::Formula(made.len()));
                made.push(Formula { curve, args, out: own[0], swings, last: ([f64::NAN; 4], 0.0) });
                continue;
            }
            let two = |l: &[(usize, usize, f64)]| -> Vec<(usize, usize, f64)> {
                l.iter().copied().filter(|r| here(r.0) || here(r.1)).collect()
            };
            let mut parts = Parts {
                resistors: two(self.resistors),
                caps: two(self.caps),
                switches: self
                    .switches
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| here(s.0) || here(s.1))
                    .map(|(i, s)| (s.0, s.1, s.2, i))
                    .collect(),
                amps: self.amps.iter().copied().filter(|a| group[a.out] == g).collect(),
                bends: Vec::new(),
                wanted: own.iter().copied().filter(|x| needed[*x]).collect(),
                meters: Vec::new(),
                nets: own,
            };
            let mut meters = vec![Vec::new(); biases.len()];
            for b in self.bends {
                if !b.into.iter().any(|i| here(i.0)) {
                    continue;
                }
                for (i, pin) in bias_pins.iter().enumerate() {
                    for &(to, share) in &b.into {
                        if to == *pin {
                            meters[i].push((parts.bends.len(), share));
                        }
                    }
                }
                parts.bends.push(b.clone());
            }
            for (i, shares) in meters.into_iter().enumerate() {
                if !shares.is_empty() {
                    biases[i].meters.push((islands.len(), parts.meters.len()));
                    parts.meters.push((i, shares));
                }
            }
            if parts.wanted.is_empty() && parts.meters.is_empty() {
                stages.extend(bias);
                continue;
            }
            let clocked: Vec<usize> =
                (0..timers.len()).filter(|t| group[timers[*t].threshold] == g).collect();
            let island = Island::new(parts, &fixed, rate, if clocked.is_empty() { 1 } else { 8 });
            stages.push(Stage::Island(islands.len()));
            let island = island.swinging(&fixed, rate, swings);
            islands.push(island);
            timed.push(clocked);
            resting.push(gates[g].clone().unwrap_or_default());
            waiting.extend(bias);
        }
        stages.extend(waiting);
        Ok(Built { islands, stages, timed, gates: resting, formulas: made })
    }

    /// For each group the amplifiers that all it does goes through, or `None` when it is also heard
    /// another way.
    fn heard_through(
        &self,
        groups: &[Vec<usize>],
        group: &[usize],
        goes: &[Vec<usize>],
        needed: &[bool],
        biases: usize,
    ) -> Vec<Option<Vec<usize>>> {
        let nets = self.from.len();
        let mut gates: Vec<Option<Vec<usize>>> = vec![None; groups.len()];
        for (g, members) in groups.iter().enumerate().rev() {
            let mut through = Some(Vec::new());
            for &a in members {
                if a >= nets || needed[a] {
                    through = None;
                }
                for &b in &goes[a] {
                    if group[b] == g {
                        continue;
                    }
                    // The amplifiers that this net only steers, if it is not a part of that group.
                    let steered: Vec<usize> = (0..biases)
                        .filter(|i| {
                            self.bends.iter().any(|x| {
                                matches!(x.law, Law::Ota(o) if o == *i)
                                    && (x.on.0 == a || x.on.1 == a)
                                    && x.into.iter().any(|t| t.0 == b)
                            })
                        })
                        .collect();
                    let part =
                        |r: &(usize, usize, f64)| (r.0 == a && r.1 == b) || (r.1 == a && r.0 == b);
                    let joined = self.resistors.iter().chain(self.caps).any(part);
                    let next = if !steered.is_empty() && !joined {
                        Some(steered)
                    } else if b < nets {
                        gates[group[b]].clone()
                    } else {
                        None
                    };
                    through = match (through, next) {
                        (Some(mut t), Some(n)) => {
                            t.extend(n);
                            t.sort_unstable();
                            t.dedup();
                            Some(t)
                        }
                        _ => None,
                    };
                }
            }
            gates[g] = through;
        }
        gates
    }
}

/// The groups of a graph's nodes that can reach each other, each before those it leads to
/// (Tarjan's algorithm).
fn groups(goes: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let n = goes.len();
    let (mut index, mut low) = (vec![usize::MAX; n], vec![0; n]);
    let (mut on, mut stack, mut out) = (vec![false; n], Vec::new(), Vec::new());
    let mut count = 0;
    for start in 0..n {
        if index[start] != usize::MAX {
            continue;
        }
        // Each entry: a node, and the next of its edges.
        let mut path = vec![(start, 0)];
        while let Some(&mut (v, ref mut edge)) = path.last_mut() {
            if *edge == 0 {
                index[v] = count;
                low[v] = count;
                count += 1;
                stack.push(v);
                on[v] = true;
            }
            if let Some(&w) = goes[v].get(*edge) {
                *edge += 1;
                if index[w] == usize::MAX {
                    path.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            if low[v] == index[v] {
                let mut group = Vec::new();
                while let Some(w) = stack.pop() {
                    on[w] = false;
                    group.push(w);
                    if w == v {
                        break;
                    }
                }
                group.sort_unstable();
                out.push(group);
            }
            path.pop();
            if let Some(&mut (p, _)) = path.last_mut() {
                low[p] = low[p].min(low[v]);
            }
        }
    }
    out.reverse();
    out
}
