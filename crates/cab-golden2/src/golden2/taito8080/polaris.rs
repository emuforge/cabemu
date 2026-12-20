//! Polaris's analog sounds, after MAME 0.289's `src/mame/midw8080/8080bw_a.cpp` (D.R. and others,
//! BSD-3-Clause), whose frequencies and some parts were measured on a board.

use forge_state::{StateIo, Stateful};

use crate::kit::discrete::{
    Ladder, Mixer, MixerParts, Noise, Norton, NortonFilter, NortonParts, Note, OneShot, Rc, STEP,
    Square, TTL, VBE, Vca, VcaParts, When, k, m, p, u,
};
use crate::state_all;

/// The supply.
const V: f64 = 12.0;

const VCO: NortonParts = NortonParts {
    r1: m(1.0),
    r2: k(680.0),
    r3: k(680.0),
    r4: m(1.0),
    r5: m(1.0),
    r6: 0.0,
    r7: 0.0,
    r8: 0.0,
    c: p(180.0),
    v: V,
};
const VCA: VcaParts = VcaParts {
    r1: m(2.7),
    r2: k(680.0),
    r3: k(680.0),
    r4: k(680.0),
    r5: k(1.0),
    r6: 0.0,
    r7: k(680.0),
    c1: u(1.0),
    v: V,
    when: [When::Not0, When::T0, When::T0, When::Always],
};

/// The sounds that the board's latches switch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switches {
    /// The music's divider.
    pub music: u8,
    /// Shot, submarine hit, ship, explosion, -, sound on.
    pub first: u8,
    /// Plane down, plane up, -, hit, hit.
    pub second: u8,
}

/// The circuits.
pub struct Polaris {
    /// The latches.
    pub on: Switches,
    /// Three volume controls, 0 to 1.
    volume: [f64; 3],
    note: Note,
    music: Ladder,
    music_out: NortonFilter,
    ping: Square,
    pings: u8,
    ping_high: bool,
    feed: OneShot,
    ping_gate: bool,
    sonar: Norton,
    sonar_out: Vca,
    noise: [Noise; 2],
    noise_out: [NortonFilter; 2],
    shot: Vca,
    submarine: Vca,
    waves: Norton,
    ship: Norton,
    explosion: Vca,
    explosion_out: [Rc; 2],
    plane: f64,
    plane_vco: Norton,
    hit: Vca,
    mixers: [Mixer; 3],
}

impl Polaris {
    /// The circuits at rest, with the volume controls at `volume` percent.
    pub fn new(volume: [u8; 3]) -> Self {
        let band =
            |c: [f64; 3]| NortonFilter::band([560.0, k(6.8), k(1002.0)], c, m(2.2), m(1.0), V);
        let noise = |hz: f64| Noise::new(hz, 17, (4, 16), false, 12);
        let mixer = |inputs: &[(f64, f64)], c_amp: f64, gain: f64| {
            Mixer::new(&MixerParts { inputs, r_f: k(50.0), c_amp, gain, ..MixerParts::NONE })
        };
        Self {
            on: Switches { music: 255, ..Switches::default() },
            volume: volume.map(|v| f64::from(v) / 100.0),
            note: Note::new(23_396.0, 3),
            music: Ladder::new(TTL, &[k(47.0), k(12.0)], (0.0, 0.0), 0.0, p(180.0)),
            music_out: NortonFilter::high(k(580.0), u(0.01), m(2.2), m(1.0), V),
            ping: Square::new(60.0 / 16.0, 0.5),
            pings: 0,
            ping_high: true,
            feed: OneShot::new(0.0015),
            ping_gate: false,
            sonar: Norton::controlled(NortonParts { r6: k(120.0), r7: m(1.0), ..VCO }),
            sonar_out: Vca::new(VcaParts {
                r3: 0.0,
                r6: k(120.0),
                r7: k(560.0),
                when: [When::Always, When::Always, When::T1, When::Not0],
                ..VCA
            }),
            noise: [noise(800.8), noise(23_396.0)],
            noise_out: [band([u(0.22), u(0.22), u(1.0)]), band([u(0.001), u(0.001), u(0.01)])],
            shot: Vca::new(VCA),
            submarine: Vca::new(VcaParts {
                when: [When::Not0, When::Always, When::T0, When::Always],
                ..VCA
            }),
            waves: Norton::free(NortonParts {
                r2: k(10.0),
                r3: k(100.0),
                r4: k(120.0),
                c: u(0.22),
                ..VCO
            }),
            ship: Norton::controlled(VCO),
            explosion: Vca::new(VcaParts {
                r3: 0.0,
                c1: u(0.33),
                when: [When::Always, When::Always, When::T0, When::Always],
                ..VCA
            }),
            explosion_out: [Rc::new(560.0, u(0.22)), Rc::new(k(6.8), u(0.22))],
            plane: 0.0,
            plane_vco: Norton::controlled(NortonParts {
                r6: k(100.0),
                r7: k(10.0),
                r8: k(100.0),
                c: u(0.002),
                ..VCO
            }),
            hit: Vca::new(VcaParts {
                r2: k(1360.0),
                r3: k(1360.0),
                when: [When::T0, When::T1, When::Nand, When::Always],
                ..VCA
            }),
            mixers: [
                mixer(
                    &[(k(66.0), u(1.0)), (k(43.0), u(1.0)), (k(20.0), u(1.0)), (k(43.0), u(1.0))],
                    0.0,
                    1.0,
                ),
                mixer(&[(k(66.0), u(1.0)), (k(110.0), u(1.0))], 0.0, 1.0),
                mixer(
                    &[(k(22.0), 0.0), (k(20.0), u(1.0)), (k(22.0), 0.0), (k(22.0), 0.0)],
                    u(1.0),
                    40_000.0,
                ),
            ],
        }
    }

    /// The next sample.
    pub fn step(&mut self) -> f64 {
        let first = |bit: u8| self.on.first >> bit & 1 != 0;
        let second = |bit: u8| self.on.second >> bit & 1 != 0;
        let (note, _) = self.note.run(self.on.music);
        let music = self.music.step(note, 0.0);
        let music = self.music_out.step(music) * self.volume[2] * 0.5376;

        // 60 Hz over 16 clocks the sonar, and a pulse every eight pings keeps the noise alive.
        self.ping.step();
        let high = self.ping.high();
        let fell = self.ping_high && !high;
        self.pings = (self.pings + u8::from(fell)) & 31;
        let gate = self.pings & 4 != 0 || first(3);
        if high && !self.ping_high {
            self.ping_gate = gate;
        }
        self.ping_high = high;
        let feed = self.feed.step(self.pings & 16 == 0);
        let top = V - VBE;
        let [slow, fast] = self.noise.each_mut().map(|n| if n.step(feed) { top } else { 0.0 });
        let low = self.noise_out[0].step(slow);
        let hiss = self.noise_out[1].step(fast);

        let sonar = self.sonar.step(true, [low, 0.0]);
        let sonar = self.sonar_out.step([gate, self.ping_gate], [sonar, 0.0]);
        let shot = self.shot.step([first(0), false], [hiss, low]);
        let submarine = self.submarine.step([first(1), false], [hiss, low]);
        let waves = self.waves.step(true, [0.0; 2]);
        let ship = self.ship.step(first(2), [waves, 0.0]);
        let boom = self.explosion.step([first(3), false], [slow, 0.0]);
        let boom = self.explosion_out[0].low(boom);
        let boom = self.explosion_out[1].low(boom);

        // The plane's note falls while it dives, and climbs back.
        let (down, up) = (second(0), second(1));
        let into = if down { -11.0 } else { 11.5 } / k(1001.0);
        let into = into + if up { 0.0 } else { 11.0 / k(101.0) };
        self.plane = (self.plane + into * STEP / u(2.2)).clamp(0.0, top);
        let plane = self.plane_vco.step(up, [self.plane, hiss]);
        let hit = self.hit.step([second(4), second(3)], [low, hiss]);

        let a = self.mixers[0].step(&[shot, sonar, hit, plane]) * self.volume[0];
        let b = self.mixers[1].step(&[ship, submarine]) * self.volume[1];
        let out = self.mixers[2].step(&[a, boom, b, music]);
        if first(5) { out } else { 0.0 }
    }
}

impl Stateful for Switches {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.music, self.first, self.second);
    }
}

impl Stateful for Polaris {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.on, self.note, self.music, self.music_out, self.ping, self.pings);
        state_all!(io, self.ping_high, self.feed, self.ping_gate, self.sonar, self.sonar_out);
        state_all!(io, self.noise, self.noise_out, self.shot, self.submarine, self.waves);
        state_all!(io, self.ship, self.explosion, self.explosion_out, self.plane);
        state_all!(io, self.plane_vco, self.hit, self.mixers);
        if io.loading() {
            self.pings &= 31;
        }
    }
}
