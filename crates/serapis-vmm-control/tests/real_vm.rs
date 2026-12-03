//! The live-VM check for Task 4 step 5.
//!
//! It needs a running crosvm and the `crosvm-control` feature, so it is ignored: the normal
//! workspace test run stays green on a machine without a VM.
//!
//! ```text
//! SERAPIS_CROSVM_SOCKET=$HOME/serapis/run/m0/crosvm.sock \
//!   cargo test -p serapis-vmm-control --features crosvm-control \
//!   --test real_vm -- --ignored
//! ```
#![cfg(feature = "crosvm-control")]

use std::path::PathBuf;

use serapis_vmm_control::{CrosvmControl, VmmControl};

fn socket() -> PathBuf {
    PathBuf::from(
        std::env::var_os("SERAPIS_CROSVM_SOCKET")
            .expect("set SERAPIS_CROSVM_SOCKET to a live crosvm --socket"),
    )
}

#[test]
#[ignore = "needs SERAPIS_CROSVM_SOCKET pointing at a live crosvm --socket"]
fn pause_and_resume_answer_on_a_live_vm() {
    let control = CrosvmControl::new(socket());

    control.pause().expect("pause");
    control.resume().expect("resume");
}
