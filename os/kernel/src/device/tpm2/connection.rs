use core::{
    ops::Range,
    ptr::{self},
};

use tock_registers::interfaces::{ReadWriteable, Readable, Writeable};
use tpm2::{Connection, Locality, ResponseHeader, Unmarshal};

use crate::device::tpm2::{
    crb::{
        CrbControlAreaRequest::cmdReady,
        CrbControlAreaStatus::{tpmIdle, tpmSts},
        CrbControlCancel::Cancel,
        CrbControlStart::CtrlStart,
        CrbRegisters,
        LocalityControl::requestAccess,
        LocalityState::{activeLocality, locAssigned},
        LocalityStatus::Granted,
    },
    mmio::MMIO,
};

#[derive(Debug, Clone)]
pub enum CrbTransactError {
    Unknown,
    TpmNotReadyAfterTimeout,
    CmdLargerThanCrbCmdArea,
    TimeoutAfterCommandSubmission,
    LocalityNotGranted,
    LocalityNotAssigned,
    RequestedLocalityNotExposedByTpm,
    TpmFatalError,
    ResponseClaimsToBeLargerThanCrbBuffer,
    ResponseClaimsToBeLargerThanPassedRspBuffer,
}
impl core::error::Error for CrbTransactError {}
impl core::fmt::Display for CrbTransactError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", core::any::type_name::<Self>())
    }
}

/// CRB Connection to a specific locality of a TPM
pub struct CrbConnection {
    loc_regs: MMIO<CrbRegisters>,
    addr: Range<u64>,
}

impl CrbConnection {
    pub fn new(loc_regs: MMIO<CrbRegisters>, addr: Range<u64>) -> Self {
        Self { loc_regs, addr }
    }

    fn active_locality(&self) -> Option<Locality> {
        let raw_loc = self.loc_regs.loc_state.read(activeLocality);

        return match raw_loc.try_into() {
            Ok(n) => Locality::from_id(n),
            Err(_) => None,
        };
    }

    fn from_acpi() -> Self {
        todo!()
    }
}

impl Connection for CrbConnection {
    type Error = CrbTransactError;

    fn transact<'a>(&mut self, locality: Locality, cmd: &[u8], rsp: &'a mut [u8]) -> Result<&'a mut [u8], Self::Error> {
        // Steps are analogous to https://github.com/go-tpm2/crb#send-state-machine-tcg-ptp

        if self.active_locality() != Some(locality) {
            return Err(CrbTransactError::RequestedLocalityNotExposedByTpm);
            // TODO: Actually somehow track which localities are available with this TPM
        }

        // Attempt to gain this locality, just to be sure:
        self.loc_regs.loc_ctrl.write(requestAccess::SET);

        // Wait for access to locality:
        for _ in 0..10_000_000 {
            if self.loc_regs.loc_sts.is_set(Granted) {
                break;
            }
        }
        if !self.loc_regs.loc_sts.is_set(Granted) {
            return Err(CrbTransactError::LocalityNotGranted);
        }
        //
        //

        // Wait for locality being assigned:
        for _ in 0..10_000_000 {
            if self.loc_regs.loc_state.is_set(locAssigned) {
                break;
            }
        }
        if !self.loc_regs.loc_state.is_set(locAssigned) {
            return Err(CrbTransactError::LocalityNotAssigned);
        }
        //
        //

        // Check for FatalError before attempting to load a command:
        if self.loc_regs.crb_ctrl_sts.is_set(tpmSts) {
            return Err(CrbTransactError::TpmFatalError);
        }

        // Tell the TPM to get ready for a command:
        self.loc_regs.crb_ctrl_req.modify(cmdReady::SET);

        // Wait for TPM to become ready for a command:
        for _ in 0..10_000_000 {
            if self.loc_regs.crb_ctrl_sts.read(tpmIdle) == 0 {
                break;
            }
        }
        if self.loc_regs.crb_ctrl_sts.read(tpmIdle) != 0 {
            return Err(CrbTransactError::TpmNotReadyAfterTimeout);
        }
        //
        //
        //  TPM is now ready.
        //
        //  Prepare the command to be sent:
        //
        //

        let cmd_area_size = self.loc_regs.crb_ctrl_cmd_size.get();
        if cmd.len() > cmd_area_size as usize {
            return Err(CrbTransactError::CmdLargerThanCrbCmdArea);
        }

        unsafe {
            ptr::copy(cmd.as_ptr(), self.loc_regs.crb_data_buffer.as_ptr() as *mut u8, cmd.len());
        }

        // Tell the tpm to start processing
        self.loc_regs.crb_ctrl_start.modify(CtrlStart::SET);

        // Poll the TPM for result ready ( CtrlStart CLEARed)
        for _ in 0..10_000_000 {
            if !self.loc_regs.crb_ctrl_start.is_set(CtrlStart) {
                break;
            }
        }
        if self.loc_regs.crb_ctrl_start.is_set(CtrlStart) {
            // Timeout:
            self.loc_regs.crb_ctrl_cancel.modify(Cancel::CancelACommand);
            return Err(CrbTransactError::TimeoutAfterCommandSubmission);
        }

        // Check for FatalError
        if self.loc_regs.crb_ctrl_sts.is_set(tpmSts) {
            return Err(CrbTransactError::TpmFatalError);
        }

        let mut response_header_bytes = [0u8; 10];
        response_header_bytes.clone_from_slice(&self.loc_regs.crb_data_buffer.as_ref()[0..10]);
        let response_header = ResponseHeader::unmarshal(&mut response_header_bytes.as_slice());

        if let Ok(response_header) = response_header {
            let rsp_size = response_header.size as usize;

            if rsp_size > self.loc_regs.crb_data_buffer.len() {
                return Err(CrbTransactError::ResponseClaimsToBeLargerThanCrbBuffer);
            }
            if rsp_size > rsp.len() {
                return Err(CrbTransactError::ResponseClaimsToBeLargerThanPassedRspBuffer);
            }

            unsafe {
                ptr::copy(self.loc_regs.crb_data_buffer.as_ptr() as *mut u8, rsp.as_mut_ptr(), rsp_size);
            }
            return Ok(&mut rsp[0..rsp_size]);
        } else {
            return Ok(rsp);
        }
    }
}
