//! The CPS-3 SCSI bus: the board's WD33C93A (`forge-wd33c93`) at `0x0514_0000` and the
//! CD-ROM drive at bus ID 1 (MAME 0.289 `capcom/cps3.cpp`: `wd33c93` at ID 7 and `cdrom` at
//! ID 1, the controller's two ports on the low byte of each half of the longword, its
//! interrupt and DMA request not wired).
//!
//! The drive answers as one with no disc, from the SCSI-2 standard (X3.131-1994): INQUIRY
//! gives a CD-ROM device (peripheral type 05h, removable), and every medium command ends in
//! CHECK CONDITION with the sense NOT READY, MEDIUM NOT PRESENT. The disc lane's SCSI CD-ROM
//! target takes its place, with the set's CD.

use forge_state::{StateIo, Stateful};
use forge_wd33c93::{Reply, ScsiBus, Wd33c93};

/// Bus ID of the CD-ROM drive.
const CDROM_ID: u8 = 1;

/// SCSI status byte GOOD.
const GOOD: u8 = 0x00;
/// SCSI status byte CHECK CONDITION.
const CHECK_CONDITION: u8 = 0x02;

/// The drive, with no disc.
#[derive(Clone, Debug, Default)]
pub(super) struct EmptyDrive;

impl ScsiBus for EmptyDrive {
    fn select(&mut self, id: u8) -> bool {
        id == CDROM_ID
    }

    fn command(&mut self, _id: u8, lun: u8, cdb: &[u8]) -> Reply {
        if lun != 0 {
            return Reply::Status(CHECK_CONDITION);
        }
        match cdb.first().copied().unwrap_or(0) {
            // INQUIRY: CD-ROM device, removable medium, SCSI-2 response data.
            0x12 => {
                let mut data = vec![0u8; 36];
                data[0] = 0x05;
                data[1] = 0x80;
                data[2] = 0x02;
                data[3] = 0x02;
                data[4] = 31;
                data[8..16].copy_from_slice(b"EMUFORGE");
                data[16..32].copy_from_slice(b"CD-ROM (EMPTY)  ");
                data[32..36].copy_from_slice(b"0001");
                let n = usize::from(cdb.get(4).copied().unwrap_or(36)).min(36);
                data.truncate(n);
                Reply::DataIn(data, GOOD)
            }
            // REQUEST SENSE: NOT READY (2), MEDIUM NOT PRESENT (3Ah).
            0x03 => {
                let mut data = vec![0u8; 18];
                data[0] = 0x70;
                data[2] = 0x02;
                data[7] = 10;
                data[12] = 0x3A;
                let n = usize::from(cdb.get(4).copied().unwrap_or(18)).min(18);
                data.truncate(n);
                Reply::DataIn(data, GOOD)
            }
            _ => Reply::Status(CHECK_CONDITION),
        }
    }

    fn data_out(&mut self, _id: u8, _lun: u8, _cdb: &[u8], _data: &[u8]) -> u8 {
        CHECK_CONDITION
    }
}

/// The controller and what is on its bus.
#[derive(Clone, Debug, Default)]
pub(super) struct Cps3Scsi {
    sbic: Wd33c93,
    drive: EmptyDrive,
}

impl Cps3Scsi {
    /// A longword read of `0x0514_0000`: port 0 (Auxiliary Status) on bits 16..23, port 1
    /// on bits 0..7, each read only when its lane is asked for (a Data read takes a byte).
    pub(super) fn read(&mut self, mask: u32) -> u32 {
        let mut v = 0;
        if mask & 0x00FF_0000 != 0 {
            v |= u32::from(self.sbic.read(false, &mut self.drive)) << 16;
        }
        if mask & 0x0000_00FF != 0 {
            v |= u32::from(self.sbic.read(true, &mut self.drive));
        }
        v
    }

    /// A longword write of `0x0514_0000`, by lane as [`Self::read`].
    pub(super) fn write(&mut self, val: u32, mask: u32) {
        if mask & 0x00FF_0000 != 0 {
            self.sbic.write(false, (val >> 16) as u8, &mut self.drive);
        }
        if mask & 0x0000_00FF != 0 {
            self.sbic.write(true, val as u8, &mut self.drive);
        }
    }

    /// Power-on reset of the controller.
    pub(super) fn reset(&mut self) {
        self.sbic = Wd33c93::new();
    }
}

impl Stateful for Cps3Scsi {
    fn state(&mut self, io: &mut StateIo) {
        self.sbic.state(io);
    }
}
