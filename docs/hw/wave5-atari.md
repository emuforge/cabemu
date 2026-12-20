# Atari raster games

The boards of `crates/cab-atari/`. The crystal of most of them is 14.318181 MHz: the 68000 and the
pixels run at half of it, the sound computer's 6502 at an eighth.

| Board | Games | Processors | Sound |
|---|---|---|---|
| `atari_gauntlet` | Gauntlet, Gauntlet II, Vindicators Part II | 68010, 6502 | YM2151, POKEY, TMS5220C |
| `atari_vindictr` | Vindicators | 68010, 6502 (JSA I) | YM2151, POKEY |
| `atari_xybots` | Xybots | 68000, 6502 (JSA I) | YM2151 |
| `atari_toobin` | Toobin' | 68010 at 8 MHz, 6502 (JSA I) | YM2151, POKEY |
| `atari_blstroid` | Blasteroids | 68000, 6502 (JSA I) | YM2151 |
| `atari_klax` | Klax | 68000 | MSM6295 |
| `atari_rampart` | Rampart | 68000 | MSM6295, YM2413 |
| `atari_foodf` | Food Fight | 68000 at 6.048 MHz | three POKEYs |
| `atari_tetris` | Atari Tetris | 6502 | two POKEYs |
| `atari_system1` | Marble Madness, Peter Pack Rat, Indiana Jones and the Temple of Doom, Road Runner, RoadBlasters | 68010, 6502 | YM2151, POKEY, TMS5220C on three cartridges |
| `atari_system2` | Paperboy, 720 Degrees, Super Sprint, Championship Sprint, APB | T-11 at 10 MHz, 6502 | YM2151, two POKEYs, TMS5220C |
| `atari_eprom` | Escape from the Planet of the Robot Monsters, Guts n' Glory | two 68000s (one in Guts n' Glory), 6502 (JSA I, JSA II) | YM2151, TMS5220C or MSM6295 |
| `atari_g1` | Pit-Fighter, Hydra | 68000 at 14.318 MHz, 6502 (JSA II) | YM2151, MSM6295 |
| `atari_g42` | Guardians of the 'Hood, Road Riot 4WD, Danger Express | 68000 at 14.318 MHz, 6502 (JSA III), ASIC65 (TMS320C15) | YM2151, MSM6295 |
| `atari_gt` | Primal Rage, T-MEK | 68EC020 at 25 MHz, TMS320C31 at 33.8688 MHz (CAGE) | four converters fed by the TMS320C31's DMA |
| `atari_jedi` | Return of the Jedi | 6502 at 2.5 MHz, 6502 at 1.512 MHz | four POKEYs, TMS5220 |
| `atari_cloak` | Cloak & Dagger | two 6502s | two POKEYs |
| `atari_vad` | Batman, ThunderJaws, Off the Wall | 68000 at 14.318 MHz in Batman, at 7.159 in the others, two of them in ThunderJaws, 6502 (JSA III, JSA II) | YM2151, MSM6295 |
| `atari_skullxbo` | Skull & Crossbones | 68000, 6502 (JSA II) | YM2151, MSM6295 |
| `atari_badlands` | Bad Lands | 68000, 6502 | YM2151 |
| `atari_cyberbal` | Cyberball, Tournament Cyberball 2072 | two 68000s, 6502 and 68000 (SAC) | YM2151, two 12-bit converters |
| `atari_cyberbal2p` | Cyberball 2072 for two players | 68000, 6502 (JSA II) | YM2151, MSM6295 |

## What the 68000 boards have in common (`common.rs`)

- A frame starts with its vertical blank and is run line by line: 262 lines of 456 cycles on most
  boards. A board says what each line's start does (interrupts, a scroll change, drawing).
- The picture is drawn from the top in pieces: up to the beam's line before a scroll register or a
  colour changes, and every 64 lines otherwise, because the motion objects' RAM is read as the
  beam comes to it. Nothing is drawn in the vertical blank, where programs set up the next picture.
- A 2804 or 2816 EEPROM keeps settings and high scores. A write goes through only after one to
  another address, and the chip locks again after each.

### Motion objects (`motion.rs`)

Objects are four words each, linked into lists. A "slip" RAM gives the first object of the list for
every eight lines, so an object is drawn only on the bands whose lists hold it. The fields' places
in the words differ from board to board (`Config`).

### Run-length coded objects (`rle.rs`)

The G1's objects can have any size. Each line of one is stored as runs, and the board zooms it as it
draws it into a frame buffer, while the other buffer is shown. A command register starts the
drawing and the erasing, so a picture may stay for several frames.

### VAD (`vad.rs`)

The video controller of Atari's last tile boards keeps the scroll registers of two playfields and
the motion objects. The characters' columns beyond the picture's edge set them line by line, and a
copy in RAM sets them at the start of each picture. It also latches the colours of the tiles that
are written next, and interrupts at a line.

### Slapstic (`cab_board::slapstic`)

A chip on the address bus chooses which of four 8 KiB banks of the protected ROM is seen. Address 0
of that ROM wakes it. Then an access to one of four addresses chooses a bank, or one of three
longer sequences does. It sees every access of the processor, also outside its ROM, and the access
that switches the bank still reads the old one.

### Sound computers (`sound.rs`)

Gauntlet's own and the JSA boards are one design: the 68000's command raises the 6502's NMI, the
6502's answer interrupts the 68000, and the coin switches are on the 6502's side. Gauntlet's
6502 is also interrupted at line 32 of every 64, a JSA board's 249.7 times a second and by the
YM2151's timers.

The TMS5220C's clock is 7.16 MHz divided by 11, or by 9 when the program asks for a higher voice. A
low-pass filter at 4 kHz follows the speech chips, which hold each sample.

Levels come from the boards' mixers as MAME has them. They count in the chips' levels there, and
forge's YM2151 and MSM6295 are a quarter as loud.

## The boards

**Gauntlet.** The playfield's bank and its vertical scroll share a word in the characters' RAM. Pen 1
of a motion object is a shadow: it flips one bit of the playfield's colour. Each of the four
players has a coin slot, a stick and two buttons; magic is also the start button.

**Vindicators.** Columns 42 to 63 of the characters lie beyond the picture's edge. Each row holds
commands there, which the video reads a row later: tile bank, scroll, and the line that interrupts.
Objects of priority 4 and up are not drawn; their pens light or darken what is under them. Each
player has two sticks, one for each tread, with a trigger and a thumb button.

**Xybots.** A motion object is in front of the playfield when its priority beats the playfield's
colour number. The stick twists to turn: L1 and R1.

**Toobin'.** The screen stands upright, 384 by 512. The two interrupts are lines of the 68010's
level: both together are level 3. One of them comes at a line that the program sets.

**Blasteroids.** The picture has 640 pixels a line, with tiles of double width. A RAM of 256 bits
says for each pair of colours whether the motion object is in front. The 68000 can halt itself to
the next horizontal blank.

**Rampart.** A bitmap of one byte a pixel, with motion objects over it. The joystick set reads its
switches where the trackball set has its first counters.

**Food Fight.** The stick is two potentiometers on an ADC0809; the left stick goes to it unchanged.
The X2212 keeps its four-bit words through a copy the program asks for.

**Atari Tetris.** The controls are on the POKEYs' pot inputs, read all at once through `ALLPOT`. Its
slapstic (137412-101) is the kind with an 8-bit bus.

**System 1.** A motherboard with the processors and the video, and a cartridge with the game. The first
32 KiB of the 68010's addresses are the motherboard's own program, and the characters' tiles are the
motherboard's too; both are in a set of their own, `atarisy1`. Without it cabemu runs
[a program and characters of its own](wave5-atari-system1.md).

The playfield is 64 by 64 tiles. A tile's upper byte and the playfield's bank go through two PROMs, which give
the graphics ROMs, the number of planes (4, 5 or 6) and the colour. The motion objects' tiles go through the
PROMs' other half. An object is one tile wide, and a list has at most 64 of them; the control register chooses
one of eight lists. An object with priority changes the playfield's colours under it; one without is hidden by those of
the playfield's first eight colours that a register names. The vertical counter takes a new value at once and goes on
from it, and the next picture starts from the register.

An object with tile `$FFFF` is not drawn. On the cartridges of Road Runner and RoadBlasters it interrupts the 68010 at the
line before its top: RoadBlasters draws its road so, with a new scroll for every two lines.

The slapstic hears the word that the 68010 fetches ahead, before what the running instruction reads.
Indiana Jones chooses its banks with a sequence that counts on that order.

The TMS5220C hangs on a 6522, whose port B has its two strobes and the speed of its clock. The ADC0809 on the
cartridges of all but Marble Madness interrupts at the end of each conversion; the games start the next one then.

- Marble Madness' trackballs stand at 45 degrees, so each counter adds up both ways. The left stick sets how
  fast the ball turns, and the mouse or a finger on the picture turns it directly.
- Road Runner's stick goes to the converter as it is: how far it is pushed sets the speed.
- RoadBlasters' wheel reads `$01` to `$7F`, `$40` straight ahead.
- Indiana Jones and Peter Pack Rat have a joystick of switches on the converter's inputs.

**System 2.** The T-11 (a PDP-11 on one chip) has 64 KiB: its RAM, the registers, an 8 KiB window on
the video memory, two on the banked ROMs, and 32 KiB of program. The slapstic chooses what the first
window shows: characters and motion objects, or one half of the playfield. Its four interrupt lines
are the vertical blank, every 64th line, an answer from the 6502, and a command that the 6502 took.

The picture is 512 by 384, at 60.1 Hz. The motion objects are one list, and an object may hang on to
the one before it. Its priority and the playfield tile's decide together whether the playfield's
upper eight pens cover it. The vertical scroll counter takes a new value at once or at the next
picture, as a bit of the register says.

The 6502 reads the coin switches, the wheels' counters and the DIP switches, and keeps the EEPROM.
Each POKEY is one side of the stereo sound. Resistors set the volumes of the three kinds of chips.

- Paperboy's handlebar is two potentiometers on an ADC0809: the left stick goes to it directly.
- 720 Degrees' stick turns in a circle. A disc of 72 teeth counts the way it went, and one of two
  teeth shows where the top is. The left stick says where it has to point, and it turns there by
  the shorter way, at most a sixth of a turn a frame (`skate.rs`).
- The Sprints' wheels turn without end: the left stick sets how fast. The pedals read `$FF` at rest
  and less when pressed.
- APB learns its pedal's travel while it is played, and before that takes a rest above `$3F` for
  gas. Here the pedal goes from `$3F` to 0. MAME's goes from `$FF` to `$C0`, so that the car there
  drives by itself until the pedal was pressed once.

**Escape from the Planet of the Robot Monsters.** Two 68000s share 64 KiB. The first starts the second,
and each can interrupt the other. A motion object's priority and its colour decide whether it is
drawn, or shades the playfield. The stick is two potentiometers on an ADC0809. Guts n' Glory, a
prototype on the same board, starts with its second button.

**G1.** Hidden columns of the characters set the playfield's scroll and tile bank for the eight lines
after them. Hydra's yoke and pedal are potentiometers: the left stick steers, R2 is the throttle.
Pit-Fighter takes a third player, whose coins go into the second slot. Their slapstics are a
137412-114 and, in Hydra, a 137412-116.

**G42.** A G1 with a JSA III. Each line of the playfield has a priority, which an object's has to reach.
The ASIC65 is a TMS320C15 with Atari's program: Road Riot's runs here. The one of Guardians was
never read out, so its few commands are answered as in MAME. The last 32 KiB of the program are
switched by a chip that watches the addresses, in another way for each game.

Road Riot learns in its switch test how far the wheel and the pedal go, and keeps that in the EEPROM.
The set's EEPROM has zeros there, and with those the game drives straight ahead at half throttle,
also in MAME. cabemu starts with the four bytes that the test writes (both copies).

**GT.** The 68EC020 mixes each pixel from tables. The playfield, the objects or the characters choose
a colour of the first table, whose three parts go through a table for each of red, green and blue.
T-MEK has a second layer of objects with a table of its own, which shines through the first or dims
it. A timer interrupts 250 times a second.

Its sound board, the CAGE, is a TMS320C31 with 64K words of RAM. The chip's boot loader copies the
program from a boot table in ROM, as TI's manual describes, and cabemu does the same without the
chip's own ROM. The DMA sends 256 words at a time from the chip's RAM to the serial port, at 88,200
words a second: 22,050 for each of four channels.

The protection chips of both games answer only what the games ask for, as in MAME. In T-MEK, two
instructions would cover the ground and the radar, and their writes are left out.

T-Mek's cabinet has a stick for each tread, and both pushed sideways slide the tank. A gamepad plays it as a
game seen from the cockpit: the left stick drives forward, back and sideways, the right stick turns (the treads
then go opposite ways), and the D-pad drives and turns.

**VAD boards.** Batman and ThunderJaws have two playfields; a tile's colour decides which one is in
front. Off the Wall has one, a paddle for each of its players, and a chip that answers in a part
of the program's addresses: cabemu answers as MAME does.

**Skull & Crossbones.** Playfield and characters have pixels of double width. Pen 1 of a motion
object is a shadow.

**Bad Lands.** The playfield does not scroll. 32 motion objects stand in a fixed RAM, two words each
apart from their tile. The YM2151 is the only sound chip, and the pedals are switches that count.

**Cyberball.** The first board plays on two monitors, two players at each, and cabemu shows them side
by side. Two 68000s share the RAM; each may write all of it but one part. The SAC is its sound
board: a 6502 as on the JSA boards, and a 68000 that writes a sample to the converters 10,000 times
a second. Tournament Cyberball 2072 adds a slapstic (137412-116). The board for two players has one
68000, one monitor and a JSA II.

**Return of the Jedi.** Each pixel's colour is chosen by the characters, the motion objects and the
playfield together, out of 1,024, so the program's colours decide what is in front. The playfield has
half the resolution both ways. Two PROMs make each second pixel of its neighbours, and each line of
the one above. The stick is two potentiometers on an ADC0809. Both 6502s are interrupted by the
line counter. The sound computer switches the speech chip's power.

**Cloak & Dagger.** The second 6502 draws a picture of 256 by 256 through eight addresses: two set the
place, and the others draw or read there and move on, each in its own direction. It draws one page
while the other is shown. The left joystick walks, the right one shoots. MAME's clocks of both
6502s and their interrupts (240 and 120 a second) are estimates, which cabemu shares.

## Against MAME 0.289

With MAME's instruction times put into forge's 68010, Gauntlet's RAM is the same as MAME's in every
frame with three players in the game. What differs with the real times:

- **The 68010.** MAME has no loop mode, leaves the count out of a shift's time, multiplies in 30
  cycles and clears a word at a long address in 14. The *M68000 User's Manual* (section 9, appendix
  A) gives loop mode, two cycles for each place of a shift, 40 and 42 cycles, and four bus cycles.
  cabemu follows the manual, so Gauntlet, Vindicators and Toobin' start a frame or so earlier.
- **The 6502.** An interrupt that comes during a taken branch within a page is taken one
  instruction later than after other instructions. MAME takes it at once.
- **Random numbers.** Vindicators, Klax and Atari Tetris stir theirs while they wait for the
  vertical blank, so a few cycles change what comes next.
- **Colours.** MAME colours a whole picture with the colours at its end. Here each line has those of
  its own time. RoadBlasters writes the road's colours right after the picture, so MAME shows them a
  picture early.
- **Timer objects.** MAME looks for the next one in the order of the list, and can miss one that comes
  before it on the screen. Here each interrupts at its line.
- **Two processors.** MAME runs the T-11 until a timer ends and then the 6502, so an answer that
  takes 50 microseconds on the board may take 2.5 milliseconds there, and System 2's games start
  some frames later. With `cabemu-dev reference --mame-slice 20` the two keep time.
- **Random numbers and two 68000s.** Robot Monsters, ThunderJaws and Cyberball stir theirs while one
  68000 waits for the other, and Batman chooses its demonstration with one.
- **When a read sees the bus.** MAME's 68000 reads some 12 cycles after its instruction starts, here
  the read has the time of its instruction's start. A loop that waits for the edge of the vertical
  blank may turn once more, and Cyberball's field is then one step of the camera apart.
- **The CAGE's sound** has the pitch, the balance and the level of MAME 0.276 and 0.289: over 47 seconds
  of one scripted fight in Primal Rage, the spectra below 5 kHz correlate at 0.98 or more.
- **System 2's timed interrupt** comes 244.14 times a second, counted from the 6502's start as in
  MAME. The board's counter runs on by itself, and its phase at the start is not known.
- **720 Degrees** chooses notes with the POKEY's random number, which is another one on every cycle.
