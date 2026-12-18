//! The CPS-3 SCSI bus: the board's WD33C93A (`forge-wd33c93`) at `0x0514_0000` and the
//! CD-ROM drive at bus ID 1 (MAME 0.289 `capcom/cps3.cpp`: `wd33c93` at ID 7 and `cdrom` at
//! ID 1, the controller's two ports on the low byte of each half of the longword, its
//! interrupt and DMA request not wired).
//!
//! The drive is forge-scsi's SCSI-2 CD-ROM (`forge_scsi::cdrom::CdRom`), with the set's CD
//! when there is one and empty otherwise. The controller completes each command at once, so
//! the adapter below runs the drive through a whole command, phase by phase, when the
//! controller hands it the command descriptor block.

use forge_scsi::cdrom::CdRom;
use forge_scsi::{Phase, Target};
use forge_state::{StateIo, Stateful};
use forge_wd33c93::{Reply, ScsiBus, Wd33c93};

/// Bus ID of the CD-ROM drive.
const CDROM_ID: u8 = 1;

/// The CD-ROM drive, seen by the controller one command at a time.
struct Drive<'a>(&'a mut CdRom);

impl Drive<'_> {
    /// After a command or its data: STATUS, COMMAND COMPLETE, bus free; the status byte.
    fn finish(&mut self) -> u8 {
        let mut status = forge_scsi::status::CHECK_CONDITION;
        loop {
            match self.0.phase() {
                Phase::Status => status = self.0.read_byte(),
                Phase::MessageIn => {
                    self.0.read_byte();
                }
                Phase::DataIn => {
                    self.0.read_byte();
                }
                Phase::DataOut => self.0.write_byte(0),
                Phase::BusFree | Phase::Command | Phase::MessageOut => return status,
            }
        }
    }
}

impl ScsiBus for Drive<'_> {
    fn select(&mut self, id: u8) -> bool {
        id == CDROM_ID && self.0.select(false)
    }

    fn command(&mut self, _id: u8, _lun: u8, cdb: &[u8]) -> Reply {
        if self.0.phase() == Phase::Command {
            self.0.write_bytes(cdb);
        }
        match self.0.phase() {
            Phase::DataIn => {
                let mut data = Vec::new();
                let mut chunk = [0u8; 2048];
                while self.0.phase() == Phase::DataIn {
                    let n = self.0.read_bytes(&mut chunk);
                    if n == 0 {
                        break;
                    }
                    data.extend_from_slice(&chunk[..n]);
                }
                let status = self.finish();
                Reply::DataIn(data, status)
            }
            // The parameter list of MODE SELECT(6) / (10); CPS-3 games send none.
            Phase::DataOut => Reply::DataOut(match cdb.first() {
                Some(0x15) => usize::from(cdb.get(4).copied().unwrap_or(0)),
                Some(0x55) => usize::from(u16::from_be_bytes([cdb[7], cdb[8]])),
                _ => 0,
            }),
            _ => Reply::Status(self.finish()),
        }
    }

    fn data_out(&mut self, _id: u8, _lun: u8, _cdb: &[u8], data: &[u8]) -> u8 {
        self.0.write_bytes(data);
        self.finish()
    }
}

/// The controller and what is on its bus.
pub(super) struct Cps3Scsi {
    sbic: Wd33c93,
    cdrom: CdRom,
}

impl Cps3Scsi {
    /// The bus with the drive holding `disc` (or empty).
    pub(super) fn new(disc: Option<forge_disc::Disc>) -> Self {
        Self { sbic: Wd33c93::new(), cdrom: CdRom::new(disc) }
    }

    /// A longword read of `0x0514_0000`: port 0 (Auxiliary Status) on bits 16..23, port 1
    /// on bits 0..7, each read only when its lane is asked for (a Data read takes a byte).
    pub(super) fn read(&mut self, mask: u32) -> u32 {
        let mut bus = Drive(&mut self.cdrom);
        let mut v = 0;
        if mask & 0x00FF_0000 != 0 {
            v |= u32::from(self.sbic.read(false, &mut bus)) << 16;
        }
        if mask & 0x0000_00FF != 0 {
            v |= u32::from(self.sbic.read(true, &mut bus));
        }
        v
    }

    /// A longword write of `0x0514_0000`, by lane as [`Self::read`].
    pub(super) fn write(&mut self, val: u32, mask: u32) {
        let mut bus = Drive(&mut self.cdrom);
        if mask & 0x00FF_0000 != 0 {
            self.sbic.write(false, (val >> 16) as u8, &mut bus);
        }
        if mask & 0x0000_00FF != 0 {
            self.sbic.write(true, val as u8, &mut bus);
        }
    }

    /// Board reset: the controller powers on, the bus is reset.
    pub(super) fn reset(&mut self) {
        self.sbic = Wd33c93::new();
        self.cdrom.bus_reset();
    }

    /// The controller's state (`WD33`).
    pub(super) fn state_controller(&mut self, io: &mut StateIo) {
        self.sbic.state(io);
    }

    /// The drive's state.
    pub(super) fn state_drive(&mut self, io: &mut StateIo) {
        self.cdrom.state(io);
    }
}
