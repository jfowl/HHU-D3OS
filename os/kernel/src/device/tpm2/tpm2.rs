use core::ops::Range;

use alloc::vec::{self, Vec};
use log::info;
use tock_registers::interfaces::{ReadWriteable, Readable};
use tpm2::{
    CommandHeader, Connection, Locality, Marshal, ResponseHeader, TpmCc,
    commands::{GetRandom, Startup, responses::GetRandom as GetRandomRsp},
};

use crate::device::tpm2::{
    acpi::try_get_crb_tpm2_via_acpi,
    connection::CrbConnection,
    consts::*,
    crb::{CrbRegisters, LocalityControl, LocalityStatus, get_locality_0_regs},
    mmio::MMIO,
    util::mmio_map,
};

pub fn init_tpm2() {
    // QEMU: The CRB interface makes a memory mapped IO region
    // in the area 0xfed40000-0xfed40fff (1 locality)
    // available to the guest operating system.
    //
    // But since QEMU also makes this device discoverable via a static ACPI table,
    // we use that instead to find the address.

    let Some(cbr_addr) = try_get_crb_tpm2_via_acpi() else {
        info!("Unable to find a TPM2 device via ACPI");
        panic!();
    };
    info!("Found TPM2 device via static ACPI table at address 0x{:x}", cbr_addr);
    let mmio_range = Range {
        start: cbr_addr,
        end: cbr_addr + 0x1000,
    };

    mmio_map(mmio_range.clone(), "tpm2");

    let loc0_regs = get_locality_0_regs(mmio_range.start);

    info!("LOC_STATE: {:#?}", loc0_regs.loc_state.extract().debug());
    info!("CTRL_REQ: {:#?}", loc0_regs.crb_ctrl_req.extract().debug());
    info!("LOC_STATUS: {:#?}", loc0_regs.loc_sts.extract().debug());
    info!("INTF_ID: {:#?}", loc0_regs.crb_intf_id.extract().debug());
    info!("CRB_STATUS: {:#?}", loc0_regs.crb_ctrl_sts.extract().debug());

    let mut conn = CrbConnection::new(loc0_regs, mmio_range.clone());

    // Attempt to start the CMD:
    // let su_cmd = Startup {
    //     startup_type: tpm2::TpmSu::Clear
    // };
    // let mut su_hdr = CommandHeader::with_sessions(false, TpmCc::Startup);
    //
    //
    // let mut cmd_buf = [0u8; Startup::MAX_SIZE + CommandHeader::MAX_SIZE];
    // let mut rsp = [0u8; 2];
    // su_hdr.marshal(&mut cmd_buf);
    // su_cmd.marshal(&mut cmd_buf);

    // Taken from https://github.com/tpm-rs/tpm-rs/blob/75437e845a44fda8046b3dcba3137b2e810a304f/crates/tpm2-tcp/README.md

    {
        // TPM2_Startup(TPM_SU_CLEAR)
        let command = [0x80, 0x01, 0, 0, 0, 0x0c, 0, 0, 0x01, 0x44, 0, 0];
        let mut response = [0u8; 4096];
        match conn.transact(Locality::ZERO, &command, &mut response) {
            Ok(_) => info!("TPM processed TPM2_Startup cmd"),
            Err(code) => info!("Failed to process cmd with TPM: {:?}", code),
        };
    }

    {
        // GetRandom
        let cmd = GetRandom { bytes_requested: 4 };
        let mut resp = [0u8; ResponseHeader::MAX_SIZE + GetRandomRsp::MAX_SIZE];
        let res = tpm2_client::run_command(&cmd, &mut conn, &mut resp);
        match res {
            Ok(rnd) => info!("Random bytes are {:#?}", rnd.random_bytes.as_slice()),
            Err(e) => info!("Command failed: {:?}", e),
        }
    }

    panic!("Time to shut down!");
}

#[derive(Debug, PartialEq)]
pub enum TpmError {
    InvalidStartMethod,
    InvalidPlattformClass,
}

//
// Concepts:
//
// - Hierarchy:
//   - Root key (derived from root seed) encrypts child keys.
//   - (4 defined: Endorsement, Owner, Plattform, Null)
//     - Null is ephemeral, root seed changes on reboot
//     - others persist
// - Handles:
//   - 32bit reference to entity/resource in TPM memory
//   - e.g. permanent handles to the 4 hierarchies
//
