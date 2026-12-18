# Konami 8/16-Bit and 4-Player Arcade Family

Between 1982 and 1994, Konami designed a continuous lineage of 2D arcade PCBs
spanning Z80 and M6809/Konami-1 golden-age classics, mid-1980s HD6309 and
custom-ASIC action boards, MC68000 Bubble System and Twin16 shooters, and
four-player 16-bit and Konami `052001` beat-'em-ups. In `cabemu`, the Konami
hardware suite lives in `crates/cab-drivers/src/konami/` and is organized into
five modules:

- **`konami/chips/`**: shared Konami custom video, priority, ROZ, math, and
  sound-communication ASICs.
- **`konami/kearly/`**: early 8-bit Z80, M6809, and Konami-1 boards (1982-1986),
  including *Time Pilot*, *Pooyan*, *Tutankham*, *Juno First*, *Roc'n Rope*,
  *Gyruss*, *Mega Zone*, *Pandora's Palace*, *Time Pilot '84*, *Track & Field*,
  *Hyper Sports*, *Road Fighter*, *Circus Charlie*, *Yie Ar Kung-Fu*, *Mikie*,
  *Super Basketball*, *Ping Pong*, *Shao-Lin's Road*, *Green Beret* (*Rush'n Attack*),
  *Jail Break*, *Finalizer*, *Iron Horse*, *Scooter Shooter*, *Konami Test Board*,
  and *Mogura Desse*.
- **`konami/kmid8/`**: mid-1980s Konami custom-ASIC boards plus early 68000
  platforms, including *Contra*, *Combat School*, *Flak Attack* (*MX5000*),
  *Haunted Castle*, *Fast Lane*, *Labyrinth Runner*, *Battlantis*, *Blades of Steel*,
  *Rock'n Rage*, *Jackal*, *Double Dribble*, *Hexion*, *Dive Bomber Squad*,
  *Nemesis* / *Gradius* / *TwinBee* / *Salamander* / *Life Force* (with clean-room
  Bubble System HLE), *Twin16* (*Gradius II*, *Vulcan Venture*, *Devil World*),
  and *WEC Le Mans 24* / *Hot Chase*.
- **`konami/k052109/`**: the `K052109` 3-layer tilemap generation, including
  *Teenage Mutant Ninja Turtles*, *TMNT: Turtles in Time*, *Sunset Riders*,
  *The Simpsons*, *X-Men*, *Vendetta*, *Escape Kids*, *Aliens*, *Parodius Da!*,
  *Crime Fighters*, *The Main Event*, *Devastators*, *Super Contra*,
  *Thunder Cross*, *Gang Busters*, *Ajax*, *'88 Games*, *Block Hole* (*Quarth*),
  *Bottom of the Ninth*, *Chequered Flag*, *Rollergames*, *S.P.Y.*,
  *Surprise Attack*, *Gradius III*, *Punk Shot*, *Lightning Fighters*,
  *Bells & Whistles*, *Golfing Greats*, *Premier Soccer*, and *Ultraman*.
- **`konami/k056832/`**: the `K056832` / `K054156` late-16-bit generation,
  including *Wild West C.O.W.-Boys of Moo Mesa*, *Bucky O'Hare*,
  *Mystic Warriors*, *Violent Storm*, *Metamorphic Force*, *Gaiapolis*,
  *Monster Maulers* (*Kyukyoku Sentai Dadandarn*), *Martial Champion*, *Xexex*,
  *Asterix*, *G.I. Joe*, *Lethal Enforcers*, *Dragon Ball Z*, *Dragon Ball Z 2*,
  and *Bishi Bashi Championship Mini Game Senshuken*.

## Shared Konami custom ASICs

All shared Konami custom chips live in `crates/cab-drivers/src/konami/chips/`
with `#![forbid(unsafe_code)]` and complete `forge-state` serialization.

| ASIC | Function | Used by |
|---|---|---|
| `Konami-1` | Encrypted M6809 opcode fetch wrapper (`pc >= boundary` XORed with `0x22`/`0x82`/`0x28`/`0x88` by `pc & 0x0A`) | *Gyruss*, *Track & Field*, *Hyper Sports*, *Circus Charlie*, *Roc'n Rope*, *Juno First*, *Super Basketball*, *Finalizer*, *Mega Zone* |
| `052001` ("Konami-2") | Custom 6809-derived CPU (`forge-hd6309` `Variant::Konami052001`) with opcode descrambling, `SETLINE` bank/control outputs, `LMUL`, `DIVX`, `BMOVE`/`MOVE`, `BSET`, and multi-bit D shifts | *The Simpsons*, *Vendetta*, *Aliens*, *Parodius*, *Crime Fighters*, *Super Contra*, *Thunder Cross*, *Ajax*, *'88 Games*, *Block Hole*, *Chequered Flag*, *Rollergames*, *Surprise Attack*, *Haunted Castle*, *Lethal Enforcers* |
| `K005849` / `K005885` | Early tilemap + sprite + IRQ custom video controllers | *Green Beret*, *Jail Break*, *Jackal*, *Double Dribble* |
| `K007121` | Dual 32x32 tilemaps with row/column scroll and 264-block sprite list (often paired two per PCB) | *Contra*, *Combat School*, *Flak Attack*, *Haunted Castle*, *Fast Lane*, *Labyrinth Runner* |
| `K007342` / `K007420` | Dual 64x32 scrolling tilemaps + 64-sprite zooming sprite generator | *Battlantis*, *Blades of Steel*, *Rock'n Rage* |
| `K007452` | 8x8 unsigned multiplier and 16/16 unsigned divider | *Contra*, *Combat School*, *Flak Attack*, *WEC Le Mans 24* |
| `K051733` | 16-bit signed divider, square-root, LFSR RNG, octant collision detector, and NMI timer | *Blades of Steel*, *Chequered Flag*, *Fast Lane*, *Labyrinth Runner*, *The Main Event*, *Devastators* |
| `K052109` / `K051962` | Three 64x32 8x8 4bpp tilemaps (`FIX`, `A`, `B`) with rowscroll, colscroll, mixed scroll, 4 char ROM banks, `RMRD` ROM readback, and IRQ/FIRQ/NMI control | *TMNT*, *TMNT 2*, *Sunset Riders*, *The Simpsons*, *X-Men*, *Vendetta*, *Aliens*, *Parodius*, *Crime Fighters*, *Main Event*, *Super Contra*, *Thunder Cross*, *Ajax*, *'88 Games*, *Block Hole*, *Bottom of the Ninth*, *Rollergames*, *S.P.Y.*, *Surprise Attack*, *Gradius III* |
| `K051960` / `K051937` | 128-sprite 16x16 4bpp zooming sprite generator with Devastators Y-zoom LUT, pen-15 shadows, VBlank DMA busy pulse, and ROM readback | *TMNT*, *Aliens*, *Crime Fighters*, *Main Event*, *Super Contra*, *Thunder Cross*, *Ajax*, *'88 Games*, *Block Hole*, *Bottom of the Ninth*, *Chequered Flag*, *S.P.Y.*, *Gradius III*, *Ultraman* |
| `K053244` / `K053245` | 128-sprite 16x16 4bpp/6bpp sprite generator with mirror X/Y, arbitrary zoom, shadow, Z-rejection, and ROM readback | *TMNT 2*, *Sunset Riders*, *Parodius*, *Rollergames*, *Surprise Attack*, *Asterix*, *Lethal Enforcers* |
| `K053246` / `K053247` / `K055673` | 256-sprite 16x16 4/5/6/8bpp sprite generator with Z-sorting (ascending or descending), mirror X/Y, zoom, custom shadows, alpha blending, and ROM readback | *The Simpsons*, *X-Men*, *Vendetta*, *Moo Mesa*, *Bucky O'Hare*, *Mystic Warriors*, *Violent Storm*, *Metamorphic Force*, *Gaiapolis*, *Xexex*, *G.I. Joe*, *Dragon Ball Z* |
| `K056832` / `K054156` / `K054157` | Four-layer paged tilemap generator (16 VRAM pages in a 4x4 grid, 4/5/6/8bpp) with linescroll, rowscroll, flip offset registers, and ROM readback | *Moo Mesa*, *Bucky O'Hare*, *Mystic Warriors*, *Violent Storm*, *Metamorphic Force*, *Gaiapolis*, *Xexex*, *Asterix*, *G.I. Joe*, *Lethal Enforcers*, *Dragon Ball Z*, *Bishi Bashi* |
| `K053251` | 5-input (`CI0..CI4`) priority encoder and palette bank selector | *TMNT 2*, *Sunset Riders*, *The Simpsons*, *X-Men*, *Vendetta*, *Parodius*, *Surprise Attack*, *Moo Mesa*, *Xexex*, *Asterix*, *G.I. Joe*, *Dragon Ball Z* |
| `K055555` / `K054338` | 8-input priority/palette/enable encoder paired with final RGB888 backdrop, 3-preset shadow/highlight, and alpha/additive color combiner | *Mystic Warriors*, *Violent Storm*, *Metamorphic Force*, *Gaiapolis*, *Monster Maulers*, *Martial Champion*, *Bishi Bashi* |
| `K051316` / `K053936` / `K053250` | PSAC (512x512 affine ROZ), PSAC2 (simple + per-scanline super ROZ), and LVC scaled scanline road/background controllers | *Ajax*, *'88 Games*, *Bottom of the Ninth*, *Chequered Flag*, *Rollergames*, *WEC Le Mans 24*, *Dive Bomber*, *Ultraman*, *Golfing Greats*, *Premier Soccer*, *Mystic Warriors*, *Xexex*, *Dragon Ball Z* |
| `K053252` | CCU CRT timing generator, V-counter readback, and `INT1`/`INT2` enable and acknowledge controller | *Vendetta*, *Rollergames*, *Hexion*, *Moo Mesa*, *Mystic Warriors*, *Xexex*, *Dragon Ball Z* |
| `K054000` | 24-bit AABB hitbox collision chip with signed 8-bit OTG delta adjustment | *Vendetta*, *Moo Mesa*, *Mystic Warriors*, *Lethal Enforcers*, *Thunder Cross II* |
| `K054321` | Bidirectional 3-latch main-to-sound communication controller with 64-step digital stereo volume | *X-Men*, *Moo Mesa*, *Mystic Warriors*, *Xexex*, *G.I. Joe*, *Lethal Enforcers* |

## Audio hardware

Konami PCBs combine standard off-the-shelf sound generators from `repos/forge`
with five custom Konami audio ASICs implemented in `forge-konami-snd`:

- **Early 8-bit audio**: `timeplt_a` Z80 + dual `AY-3-8910` (`forge-ym2149`)
  with RC filter control; `trackfld_a` Z80 + `SN76496` (`forge-sn76489`) +
  `VLM5030` 10-pole LPC speech (`forge-vlm5030`) + 8-bit DAC (plus `MSM5205`
  ADPCM on *Hyper Sports*); and *Gyruss*'s dedicated Z80 + I8039 + five
  `AY-3-8910` stereo/DAC sound board.
- **Mid-80s and Nemesis/Bubble System**: `YM2151` (`forge-ym2151`), `YM2203`
  (`forge-ym2203`), `YM3812` (`forge-opl`), `K005289` dual-channel wavetable
  timer, `K051649` 5-channel SCC wavetable synth, `K007232` dual-channel 7-bit
  PCM sample player, `VLM5030` speech, and `uPD7759` ADPCM (`forge-upd7759`).
- **16-bit and 4-player era**: `YM2151` + `K007232` (*TMNT*, *Aliens*,
  *Crime Fighters*, *Super Contra*, *Thunder Cross*, *Gradius III*),
  `YM2151` + `K053260` 4-channel PCM/KADPCM with dual-CPU comm latches (*TMNT 2*,
  *Sunset Riders*, *The Simpsons*, *Vendetta*, *Parodius*, *Asterix*), and
  `K054539` 8-channel stereo PCM/4-bit DPCM with 16 KiB reverb RAM and 480 Hz
  timer IRQ (*X-Men*, *Moo Mesa*, *Bucky O'Hare*, *Mystic Warriors*,
  *Violent Storm*, *Metamorphic Force*, *Gaiapolis*, *Xexex*, *G.I. Joe*,
  *Lethal Enforcers*, *Bishi Bashi*).

All audio chips run at their hardware-native sample rates and are mixed and
resampled cleanly through `cab_sched::AudioMixer`.

## Clean-room Bubble System HLE

Konami's 1985 Bubble System boards (*Gradius*, *TwinBee*, *RF-2*, *Konami GT*)
store game code in magnetic bubble memory loaded into 68000 RAM by an on-board
boot ROM (`bubsys.zip`) after a heater warmup countdown. In `cabemu`, the
`nemesis` driver provides a clean-room Bubble System HLE loader that loads the
bubble image directly into 68000 program/character/sound RAM and initializes
the 68000 vectors and registers so Bubble System titles boot straight into
attract mode with zero external `bubsys.zip` BIOS archive required.

## Controls and cabinet adaptations

Every Konami driver works out of the box on a standard modern gamepad and
keyboard with zero manual remapping:

- **4-player cabinets** (*TMNT*, *TMNT 2*, *Sunset Riders*, *The Simpsons*,
  *X-Men*, *Vendetta*, *Crime Fighters*, *The Main Event*, *Moo Mesa*,
  *Bucky O'Hare*, *Mystic Warriors*, *Violent Storm*, *Metamorphic Force*,
  *G.I. Joe*, *Punk Shot*): all 4 player ports map directly from
  `FrameInput::pads[0..4]` including per-player Coin and Start switches.
- **Light-gun cabinet** (*Lethal Enforcers*): both guns take the shared
  `cab_drivers::gun` aim (stick position or mouse). The aim maps onto `GUNX` and
  `GUNY` of MAME `lethal.cpp` (`16..=303`, `10..=233`), both reversed on
  `lethalenj`; the game reloads by a shot off the screen, which the second button
  (`L2` / `BTN2` / right click) or `BTN3` makes.
- **Driving cabinets** (*WEC Le Mans 24*, *Hot Chase*, *Chequered Flag*, *Konami GT*,
  *Hyper Crash*, *Road Fighter*) play on the driving layout (`cab_board::drive`,
  [using](../using.md#driving-games)): Left Stick X or the D-pad steers (Konami GT's endless
  wheel turns as far as the stick is pushed), `R2`/`A` accelerates, `L2`/`B` brakes, and
  `R1` changes the Low/High gear lever (`L1` is Low). Road Fighter has no lever: its cabinet
  has a low-speed and a high-speed accelerator button (MAME `hyperspt.cpp` buttons 1 and 2).
  `R2`/`A` is low speed and `R1`/`X` high speed. The game moves a standing car off only in
  low speed and stays in low while both are held.
- **Hyper Sports / Track & Field tilemap on a flipped screen**: the board turns the 64x32
  tilemap and its row scroll counts the other way (`scrollx = -scrollx` in MAME
  `hyperspt.cpp` and `trackfld.cpp`). Road Fighter plays with the screen flipped, so the road
  scrolls by this rule in every race.
- **Sports / Track & Field cabinets** (*Track & Field*, *Hyper Sports*,
  *'88 Games*): map Run Left / Run Right / Action comfortably to `BTN1` / `BTN2`
  / `BTN3` as well as D-pad `LEFT` / `RIGHT` / `UP`.

## Savestates and determinism

Every Konami board driver serializes its complete CPU state (`forge-z80`,
`forge-m6809`, `forge-hd6309`, `forge-m6800`, `forge-m68000`, `forge-mcs48`),
custom ASIC registers and VRAM/sprite buffers, palette RAM, EEPROM/NVRAM, and
audio synthesizers through versioned `forge-state` sections with deterministic
per-frame execution and zero external clock or RNG dependencies.
