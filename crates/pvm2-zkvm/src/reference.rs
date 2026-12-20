//! Run a PVM2 program on nub-exec's reference interpreter (metered), for cross-checks and
//! for producing large public starting states (e.g. DOOM after `zk_init`).

use nub_program::ProgramBlob;
use nub_program::abi::CODE_BASE;

use crate::micro::NSLOTS;

/// Returns (exit, gas left, registers, data memory image, pc).
pub fn run(
    blob: &ProgramBlob,
    ep: u8,
    args: [u64; 4],
    gas: u64,
    host: &mut dyn nub_exec::ecall::EcallHandler,
    ram: Option<&[u8]>,
) -> (nub_exec::exit::ExitReason, u64, [u64; NSLOTS], Vec<u8>, u64) {
    use nub_exec::gas::GasCounter;
    use nub_exec::interp::Interpreter;
    use nub_exec::mem::{Access, CopyingMemory};
    use nub_exec::predecode::predecode;
    use nub_exec::regs::Regs;
    use nub_program::abi::DATA_BASE;
    struct Halt0;
    impl nub_exec::ecall::EcallHandler for Halt0 {
        fn handle(&mut self, k: nub_exec::ecall::EcallKind, _r: &mut Regs, _m: &mut dyn nub_exec::mem::Memory) -> nub_exec::ecall::EcallResult {
            match k {
                nub_exec::ecall::EcallKind::Ecalli(0) => nub_exec::ecall::EcallResult::Exit(nub_exec::exit::ExitReason::Halt),
                _ => nub_exec::ecall::EcallResult::Exit(nub_exec::exit::ExitReason::Panic),
            }
        }
    }
    let e = &blob.endpoints[&ep];
    let mut image = blob.memory_image();
    if let Some(r) = ram {
        let n = r.len().min(image.len());
        image[..n].copy_from_slice(&r[..n]);
    }
    let mut mem = CopyingMemory::new();
    mem.base = DATA_BASE;
    mem.map_region(DATA_BASE as u64, image.len() as u64, Access::ReadWrite, Some(&image)).unwrap();
    for r in blob.regions.iter().filter(|r| r.kind.is_read_only()) {
        let off = (r.start() - DATA_BASE as u64) as usize;
        mem.map_region(r.start(), r.size(), Access::ReadOnly, Some(&image[off..off + r.size() as usize])).unwrap();
    }
    mem.set_code_region(CODE_BASE, blob.code.len() as u32);
    let mut regs = Regs::new();
    regs.pc = e.entry_pc;
    for (&i, &v) in &e.initial_regs {
        if (i as usize) < NSLOTS {
            regs.gpr[i as usize] = v;
        }
    }
    for (i, v) in args.iter().enumerate() {
        regs.gpr[7 + i] = *v;
    }
    let pre = predecode(&blob.code);
    let mut g = GasCounter::new(gas);
    let _ = Halt0;
    let exit = Interpreter::run(&pre, &blob.code, CODE_BASE, &mut regs, &mut mem, &mut g, host);
    let ram: Vec<u8> = (0..image.len()).map(|i| mem.read_u8(DATA_BASE + i as u32).unwrap_or(0)).collect();
    (exit, g.remaining(), regs.gpr, ram, regs.pc)
}
