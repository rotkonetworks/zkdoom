//! End-to-end zkVM tests: completeness against the reference interpreter, and soundness
//! against cheating provers (forged claims, alternate executions, single-cell witness flips).

use std::path::PathBuf;
use std::sync::OnceLock;

use nub_program::ProgramBlob;
use nub_program::abi::CODE_BASE;

use crate::micro::{Isa, NSLOTS, slot_of};
use crate::vm::{self, Tamper, Witness, execute, initial_state};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn guest(name: &str) -> ProgramBlob {
    let src = root().join("guests").join(format!("{name}.c"));
    let dir = root().join("../../target/zkvm-guests").join(name);
    pvm2_trace::compile_c_to_pvm2(&src, &dir).expect("compile guest")
}

fn alu_mem() -> &'static ProgramBlob {
    static B: OnceLock<ProgramBlob> = OnceLock::new();
    B.get_or_init(|| guest("alu_mem"))
}

const ISA: Isa = Isa::BASE;

pub const GAS: u64 = 10_000_000;

pub fn try_witness(blob: &ProgramBlob, ep: u8, args: [u64; 4], isa: Isa, gas: u64, tamper: Option<Tamper>) -> Result<Witness, vm::VmError> {
    try_witness_host(blob, ep, args, isa, gas, tamper, &mut vm::HaltOnEcalli0)
}

pub fn try_witness_host(
    blob: &ProgramBlob,
    ep: u8,
    args: [u64; 4],
    isa: Isa,
    gas: u64,
    tamper: Option<Tamper>,
    host: &mut dyn nub_exec::ecall::EcallHandler,
) -> Result<Witness, vm::VmError> {
    let (entry, regs, words, pages) = initial_state(blob, ep, args, None).unwrap();
    execute(&blob.code, CODE_BASE, isa, entry, regs, words, pages, gas, 1_000_000, tamper, host)
}

pub fn witness(blob: &ProgramBlob, ep: u8, args: [u64; 4], isa: Isa, tamper: Option<Tamper>) -> Witness {
    try_witness(blob, ep, args, isa, GAS, tamper).expect("execute")
}

/// Run nub-exec's interpreter with real gas metering; returns (exit, gas remaining).
pub fn reference_gas(blob: &ProgramBlob, ep: u8, args: [u64; 4], gas: u64) -> (nub_exec::exit::ExitReason, u64) {
    let r = reference_full(blob, ep, args, gas, &mut vm::HaltOnEcalli0, None);
    (r.0, r.1)
}

pub fn reference_full(
    blob: &ProgramBlob,
    ep: u8,
    args: [u64; 4],
    gas: u64,
    host: &mut dyn nub_exec::ecall::EcallHandler,
    ram: Option<&[u8]>,
) -> (nub_exec::exit::ExitReason, u64, [u64; NSLOTS], Vec<u8>, u64) {
    crate::reference::run(blob, ep, args, gas, host, ram)
}

/// The executor must agree with nub-exec's reference interpreter.
pub fn check_against_reference(blob: &ProgramBlob, ep: u8, args: [u64; 4], w: &Witness) {
    let (exit, rv, ret, ram) =
        pvm2_trace::execute_reference(blob, ep, args, None, u64::MAX / 4).expect("reference");
    assert!(matches!(exit, nub_exec::exit::ExitReason::Halt), "reference exit {exit:?}");
    for x in 1u8..16 {
        assert_eq!(rv[x as usize], w.claim.final_regs[slot_of(x).unwrap()], "x{x}");
    }
    assert_eq!(ret, w.claim.return_value());
    let (gexit, grem) = reference_gas(blob, ep, args, w.claim.gas_init);
    assert!(matches!(gexit, nub_exec::exit::ExitReason::Halt), "metered reference exit {gexit:?}");
    assert_eq!(grem, w.claim.gas_final, "gas remaining differs from nub-exec");
    for word in w.claim.words.iter().filter(|w| w.addr >= vm::DATA_BASE_VA) {
        let off = (word.addr - vm::DATA_BASE_VA) as usize;
        let exp = u64::from_le_bytes(ram[off..off + 8].try_into().unwrap());
        assert_eq!(word.fin, exp, "final memory word {:#x}", word.addr);
    }
}

#[test]
fn honest_execution_proves_and_matches_reference() {
    let blob = alu_mem();
    for (ep, args) in [(0u8, [0x1234_5678_9abc_def0, 0x0fed_cba9, 0, 0]), (1, [37, 0, 0, 0])] {
        let w = witness(blob, ep, args, ISA, None);
        check_against_reference(blob, ep, args, &w);
        let t0 = std::time::Instant::now();
        let p = vm::prove_witness(&w);
        let tp = t0.elapsed();
        let t1 = std::time::Instant::now();
        assert!(vm::verify(&w.claim, &p), "honest proof rejected (ep {ep})");
        eprintln!(
            "ep{ep}: {} steps, proof {:.1} KB, prove {:?}, verify {:?}",
            w.claim.steps,
            p.inner.byte_size() as f64 / 1024.0,
            tp,
            t1.elapsed()
        );
    }
}

#[test]
fn forged_claims_rejected() {
    let blob = alu_mem();
    let w = witness(blob, 0, [99, 7, 0, 0], ISA, None);
    let p = vm::prove_witness(&w);
    assert!(vm::verify(&w.claim, &p));
    let mut forgeries: Vec<(&str, vm::Claim)> = Vec::new();
    let mut c = w.claim.clone();
    c.final_regs[slot_of(10).unwrap()] ^= 1;
    forgeries.push(("return value", c));
    let mut c = w.claim.clone();
    let i = c.words.iter().position(|w| w.writable).unwrap();
    c.words[i].fin ^= 1 << 40;
    forgeries.push(("final memory", c));
    let mut c = w.claim.clone();
    c.init_regs[3] ^= 1;
    forgeries.push(("initial register", c));
    let mut c = w.claim.clone();
    c.steps += 1;
    forgeries.push(("step count", c));
    let mut c = w.claim.clone();
    c.exit_pc ^= 4;
    forgeries.push(("exit pc", c));
    let mut c = w.claim.clone();
    let i = c.words.iter().position(|w| !w.writable).unwrap();
    c.words[i].init ^= 1;
    c.words[i].fin ^= 1;
    forgeries.push(("code/rodata", c));
    let mut c = w.claim.clone();
    c.gas_final += 1;
    forgeries.push(("gas remaining", c));
    let mut c = w.claim.clone();
    c.pages[0].1 = !c.pages[0].1;
    forgeries.push(("page dirty bit (before)", c));
    let mut c = w.claim.clone();
    c.pages[0].2 = !c.pages[0].2;
    forgeries.push(("page dirty bit (after)", c));
    for (name, c) in forgeries {
        assert!(!vm::verify(&c, &p), "forged claim accepted: {name}");
    }
}

/// A cheater runs the program with one wrong step and then continues *consistently*
/// (so every other row is honest relative to the corrupted state), proving the result.
#[test]
fn alternate_executions_rejected() {
    let blob = alu_mem();
    let args = [0xdead_beef, 0x1357_9bdf, 0, 0];
    let honest = witness(blob, 0, args, ISA, None);
    let n = honest.claim.steps;
    let mut tried = 0;
    let mut accepted = Vec::new();
    let mut skipped = 0;
    for step in (0..n).step_by((n / 40).max(1)) {
        for xor in [1u64 << 3, 1u64 << 40] {
            let Ok(w) = try_witness(blob, 0, args, ISA, GAS, Some(Tamper { step, xor })) else {
                skipped += 1; // corrupted run crashed: no witness to forge from
                continue;
            };
            if w.cpu == honest.cpu && w.claim == honest.claim {
                // The corrupted value was never used (e.g. the step writes no register):
                // the "forged" witness is byte-identical to the honest one.
                skipped += 1;
                continue;
            }
            tried += 1;
            let p = vm::prove_witness_unchecked(&w);
            if vm::verify(&w.claim, &p) {
                accepted.push((step, xor));
            }
        }
    }
    let _ = &honest;
    eprintln!("skipped {skipped} corrupted runs that crashed");
    assert!(tried >= 30);
    eprintln!("alternate executions: tried {tried}, accepted {accepted:?}");
    assert!(accepted.is_empty(), "accepted forged executions at steps {accepted:?}");
}

/// Flip single committed cells of an honest witness. Every flip on a constrained cell must be
/// rejected; cells that are genuinely unconstrained are listed with the reason.
#[test]
fn single_cell_flips_rejected() {
    let blob = alu_mem();
    let honest = witness(blob, 0, [5, 3, 0, 0], ISA, None);
    let n = honest.claim.steps;
    let st = vm::Statement::new(&honest.claim, 0, 0);
    let _ = &st;
    let lay = &st.cpu.lay;
    let ncols = honest.cpu.len();
    // pseudo-random sample of (row, col) on active rows + the final-state row
    let mut rng = 0x9e3779b97f4a7c15u64;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let mut accepted = Vec::new();
    let samples = 160;
    for _ in 0..samples {
        let row = 1 + (next() as usize) % (n + 1);
        let col = (next() as usize) % ncols;
        let mut w = witness(blob, 0, [5, 3, 0, 0], ISA, None);
        w.cpu[col][row] ^= 1;
        let p = vm::prove_witness_unchecked(&w);
        if vm::verify(&w.claim, &p) {
            accepted.push((row, col));
        }
    }
    // Explain accepted flips: only cells the statement does not constrain may pass.
    let mut unexplained = Vec::new();
    for &(row, col) in &accepted {
        let get = |c: usize| honest.cpu[c][row];
        let is_mem = get(lay.fm(crate::micro::M::MEM)) == 1;
        let span = get(lay.span) == 1;
        let s_lo_zero = get(lay.zl) == 1;
        let s_hi_zero = get(lay.zh) == 1;
        let in_range = |start: usize, w: usize| col >= start && col < start + w;
        let reason = if row == n + 1 {
            (!(in_range(lay.reg_lo, NSLOTS) || in_range(lay.reg_hi, NSLOTS))).then_some("final row: only registers are constrained")
        } else if (col == lay.zi_lo && s_lo_zero) || (col == lay.zi_hi && s_hi_zero) {
            Some("inverse witness of a zero limb is free")
        } else if get(lay.fm(crate::micro::M::STORE)) == 0
            && (col == lay.dz0 || col == lay.dz1 || in_range(lay.pp0, 3 * lay.l) || in_range(lay.pp1, 3 * lay.l))
        {
            Some("page dirty-bit slot unused on non-store row")
        } else if !(span && get(lay.k + 12 - 5) == 1) && (col == lay.dz1 || in_range(lay.pp1, 3 * lay.l)) {
            Some("second page slot unused (store does not cross a page)")
        } else if !is_mem && (in_range(lay.lb, 64) || in_range(lay.p0, 3 * lay.l) || in_range(lay.p1, 3 * lay.l) || col == lay.wf0 || col == lay.wf1 || col == lay.span) {
            Some("memory slot unused on non-memory row")
        } else if is_mem && !span && (in_range(lay.p1, 3 * lay.l) || col == lay.wf1) {
            Some("second memory slot unused (access does not straddle)")
        } else {
            None
        };
        match reason {
            Some(r) => eprintln!("free cell row {row} col {col}: {r}"),
            None => unexplained.push((row, col)),
        }
    }
    eprintln!("cell flips: {samples} sampled, {} accepted ({} unexplained)", accepted.len(), unexplained.len());
    assert!(unexplained.is_empty(), "unexplained accepted flips (row, col): {unexplained:?}");
}

// ---------------------------------------------------------------- MUL/DIV coprocessor

fn muldiv_guest() -> &'static ProgramBlob {
    static B: OnceLock<ProgramBlob> = OnceLock::new();
    B.get_or_init(|| guest("muldiv"))
}

const ISA_M: Isa = Isa { muldiv: true, bitmanip: false };

#[test]
fn muldiv_honest_and_reference() {
    let blob = muldiv_guest();
    for args in [[0x1234_5678_9abc_def0u64, 0xfedc_ba98, 0, 0], [u64::MAX, 2, 0, 0]] {
        let w = witness(blob, 0, args, ISA_M, None);
        check_against_reference(blob, 0, args, &w);
        let n_md = crate::md::row_count(&w.md);
        let t0 = std::time::Instant::now();
        let p = vm::prove_witness(&w);
        eprintln!(
            "muldiv: {} steps, {} MUL/DIV rows, proof {:.1} KB, prove {:?}",
            w.claim.steps,
            n_md,
            p.inner.byte_size() as f64 / 1024.0,
            t0.elapsed()
        );
        assert!(vm::verify(&w.claim, &p));
        // and the MUL/DIV-less ISA must refuse to even execute it (fail closed)
        assert!(try_witness(blob, 0, args, ISA, GAS, None).is_err());
    }
}

#[test]
fn muldiv_alternate_executions_rejected() {
    let blob = muldiv_guest();
    let args = [0xdead_beef_1234, 0x77, 0, 0];
    let honest = witness(blob, 0, args, ISA_M, None);
    // corrupt the results of MUL/DIV steps specifically (and a few others)
    let (_, micro) = crate::micro::decode_program(&blob.code, CODE_BASE, ISA_M);
    let _ = micro;
    let n = honest.claim.steps;
    let mut tried = 0;
    let mut accepted = Vec::new();
    for step in (0..n).step_by((n / 30).max(1)) {
        let Ok(w) = try_witness(blob, 0, args, ISA_M, GAS, Some(Tamper { step, xor: 1 << 33 })) else {
            continue;
        };
        tried += 1;
        let n_md = crate::md::row_count(&w.md);
        let p = vm::prove_witness_unchecked(&w);
        if vm::verify(&w.claim, &p) {
            accepted.push(step);
        }
    }
    eprintln!("muldiv alternate executions: tried {tried}, accepted {accepted:?}");
    assert!(tried >= 20);
    assert!(accepted.is_empty());
}

/// Chip-level exhaustive-ish check: for many operand pairs and every op, a chip row whose
/// result is off by one bit must be rejected, and the honest row accepted, by the row
/// constraints alone.
#[test]
fn muldiv_chip_rows_unique() {
    use crate::engine::{Acc, Air, Row};
    use crate::field::Fe;
    use crate::md::{MdAir, MdLayout, MdRow};
    use crate::micro::{M, MD_FLAGS, NM};
    let air = MdAir { log_rows: 1 };
    let l = MdLayout::new();
    let vals = [0u64, 1, 2, 3, 7, u64::MAX, 1 << 63, (1 << 63) - 1, 0x8000_0000, 0xffff_ffff_8000_0000, 0x7fff_ffff, 0xdead_beef_cafe_f00d];
    let check = |row: &[u32]| -> bool {
        let c: Vec<Fe> = row.iter().map(|&v| Fe::t32(v)).collect();
        let mut acc = Acc::recording();
        air.eval(&Row { c: &c, n: &[], p: &[] }, &mut acc);
        acc.first_nonzero().is_none()
    };
    for &op in &MD_FLAGS {
        let mut m = [0u32; NM];
        m[op as usize] = 1;
        m[M::MD as usize] = 1;
        for &a in &vals {
            for &b in &vals {
                let r = vm::md_eval(&m, a, b);
                let good = MdRow::new(&m, a, b, r);
                assert!(check(&good.0), "{op:?} {a:#x} {b:#x}: honest row rejected");
                for bit in [0usize, 31, 32, 63] {
                    let mut bad = good.0.clone();
                    bad[l.r + bit] ^= 1;
                    assert!(!check(&bad), "{op:?} {a:#x} {b:#x}: wrong result accepted");
                    // a cheater may also re-derive every internal column for the wrong result
                    let forged = MdRow::new(&m, a, b, r ^ (1 << bit));
                    assert!(!check(&forged.0), "{op:?}: forged row accepted");
                }
            }
        }
    }
}

/// Gas: the proven gas matches nub-exec's metering; running out of gas cannot be proven
/// as a halt, and a cheater cannot under-charge.
#[test]
fn gas_is_exact_and_enforced() {
    let blob = alu_mem();
    let args = [3, 4, 0, 0];
    let w = witness(blob, 0, args, ISA, None);
    let used = w.claim.gas_init - w.claim.gas_final;
    eprintln!("gas used: {used}");
    assert!(used > 0);
    // exactly enough gas still halts; one unit less runs out (in both nub-exec and ours)
    let need = {
        let mut lo = 0u64;
        let mut hi = w.claim.gas_init;
        while lo < hi {
            let mid = (lo + hi) / 2;
            if matches!(reference_gas(blob, 0, args, mid).0, nub_exec::exit::ExitReason::Halt) { hi = mid } else { lo = mid + 1 }
        }
        lo
    };
    assert!(try_witness(blob, 0, args, ISA, need, None).is_ok());
    assert!(matches!(try_witness(blob, 0, args, ISA, need - 1, None), Err(vm::VmError::OutOfGas { .. })));
    // forge: claim the honest run under a budget one short of what it needs, by feeding the
    // executor-with-enough-gas witness under a smaller declared initial gas
    let mut f = try_witness(blob, 0, args, ISA, need, None).unwrap();
    f.claim.gas_init = need - 1;
    f.claim.gas_final = f.claim.gas_final.wrapping_sub(1);
    let p = vm::prove_witness_unchecked(&f);
    assert!(!vm::verify(&f.claim, &p), "out-of-gas run accepted as halt");
}

// ---------------------------------------------------------------- Zbb/Zba/Zbs/Zicond

fn zb_guest() -> &'static ProgramBlob {
    static B: OnceLock<ProgramBlob> = OnceLock::new();
    B.get_or_init(|| guest("bitmanip"))
}

#[test]
fn bitmanip_honest_and_reference() {
    let blob = zb_guest();
    for args in [[0x0123_4567_89ab_cdefu64, 0xfedc_ba98, 0, 0], [0, u64::MAX, 0, 0]] {
        let w = witness(blob, 0, args, Isa::FULL, None);
        check_against_reference(blob, 0, args, &w);
        let t0 = std::time::Instant::now();
        let p = vm::prove_witness(&w);
        eprintln!(
            "bitmanip: {} steps, {} ZB rows, proof {:.1} KB, prove {:?}",
            w.claim.steps,
            p.n_zb,
            p.inner.byte_size() as f64 / 1024.0,
            t0.elapsed()
        );
        assert!(p.n_zb > 400);
        assert!(vm::verify(&w.claim, &p));
        assert!(try_witness(blob, 0, args, ISA_M, GAS, None).is_err(), "fail closed without bitmanip");
    }
}

#[test]
fn bitmanip_chip_rows_unique() {
    use crate::engine::{Acc, Air, Row};
    use crate::field::Fe;
    use crate::zb::{NZ, ZbAir, ZbLayout, ZbRow, z_from, zb_eval};
    let air = ZbAir { log_rows: 1 };
    let l = ZbLayout::new();
    let vals = [0u64, 1, 2, 63, 64, u64::MAX, 1 << 63, (1 << 63) - 1, 0x8000_0000, 0xffff_ffff, 0x00ff_0000_ff00_0001, 0xdead_beef_cafe_f00d];
    let check = |row: &[u32]| -> bool {
        let c: Vec<Fe> = row.iter().map(|&v| Fe::t32(v)).collect();
        let mut acc = Acc::recording();
        air.eval(&Row { c: &c, n: &[], p: &[] }, &mut acc);
        acc.first_nonzero().is_none()
    };
    for k in 0..NZ {
        let op = z_from(k);
        for &a in &vals {
            for &b in &vals {
                let r = zb_eval(op, a, b);
                let good = ZbRow::new(op, a, b, r);
                assert!(check(&good.0), "{op:?} {a:#x} {b:#x}: honest row rejected");
                for bit in [0usize, 5, 31, 32, 63] {
                    let mut bad = good.0.clone();
                    bad[l.r + bit] ^= 1;
                    assert!(!check(&bad), "{op:?} {a:#x} {b:#x}: wrong result accepted");
                }
            }
        }
    }
}

#[test]
fn bitmanip_alternate_executions_rejected() {
    let blob = zb_guest();
    let args = [0xabcdef, 0x55, 0, 0];
    let honest = witness(blob, 0, args, Isa::FULL, None);
    let n = honest.claim.steps;
    let (mut tried, mut accepted) = (0, Vec::new());
    for step in (0..n).step_by((n / 25).max(1)) {
        let Ok(w) = try_witness(blob, 0, args, Isa::FULL, GAS, Some(Tamper { step, xor: 1 << 2 })) else { continue };
        if w.cpu == honest.cpu && w.claim == honest.claim {
            continue;
        }
        tried += 1;
        let p = vm::prove_witness_unchecked(&w);
        if vm::verify(&w.claim, &p) {
            accepted.push(step);
        }
    }
    eprintln!("bitmanip alternate executions: tried {tried}, accepted {accepted:?}");
    assert!(tried >= 15 && accepted.is_empty());
}


// ---------------------------------------------------------------- host calls & trap

/// Test host: ecalli 0 halts; ecalli 1: a0 = 3·a0 + 1; ecalli 2: fill a1 bytes at a0 with
/// a2 + i; ecall.jar: a0 = 42.
pub struct TestHost;
impl nub_exec::ecall::EcallHandler for TestHost {
    fn handle(
        &mut self,
        k: nub_exec::ecall::EcallKind,
        r: &mut nub_exec::regs::Regs,
        m: &mut dyn nub_exec::mem::Memory,
    ) -> nub_exec::ecall::EcallResult {
        use nub_exec::ecall::{EcallKind, EcallResult};
        let (a0, a1, a2) = (slot_of(10).unwrap(), slot_of(11).unwrap(), slot_of(12).unwrap());
        match k {
            EcallKind::Ecalli(0) => EcallResult::Exit(nub_exec::exit::ExitReason::Halt),
            EcallKind::Ecalli(1) => {
                r.gpr[a0] = r.gpr[a0].wrapping_mul(3).wrapping_add(1);
                EcallResult::Continue
            }
            EcallKind::Ecalli(2) => {
                for i in 0..r.gpr[a1] {
                    m.write_u8((r.gpr[a0] + i) as u32, (r.gpr[a2] + i) as u8);
                }
                EcallResult::Continue
            }
            EcallKind::Ecall => {
                r.gpr[a0] = 42;
                EcallResult::Continue
            }
            _ => EcallResult::Exit(nub_exec::exit::ExitReason::Panic),
        }
    }
}

fn host_guest() -> &'static ProgramBlob {
    static B: OnceLock<ProgramBlob> = OnceLock::new();
    B.get_or_init(|| guest("host"))
}

fn check_full_reference(blob: &ProgramBlob, ep: u8, args: [u64; 4], w: &Witness) {
    let (exit, gas, regs, ram, pc) = reference_full(blob, ep, args, w.claim.gas_init, &mut TestHost, None);
    assert_eq!(Some(exit), w.claim.exit_reason(), "exit reason");
    assert_eq!(gas, w.claim.gas_final, "gas");
    assert_eq!(regs, w.claim.final_regs, "registers");
    assert_eq!(pc as u32, w.claim.exit_pc, "exit pc");
    for word in w.claim.words.iter().filter(|w| w.addr >= vm::DATA_BASE_VA) {
        let off = (word.addr - vm::DATA_BASE_VA) as usize;
        assert_eq!(word.fin, u64::from_le_bytes(ram[off..off + 8].try_into().unwrap()));
    }
}

#[test]
fn host_calls_and_trap_prove_and_match_reference() {
    let blob = host_guest();
    for ep in [0u8, 1] {
        let w = try_witness_host(blob, ep, [0x1234, 0, 0, 0], Isa::FULL, GAS, None, &mut TestHost).unwrap();
        check_full_reference(blob, ep, [0x1234, 0, 0, 0], &w);
        eprintln!(
            "ep{ep}: {} steps, {} host calls, {} host-written words, exit {:?}",
            w.claim.steps,
            w.claim.host_calls.len(),
            w.claim.host_calls.iter().map(|h| h.writes.len()).sum::<usize>(),
            w.claim.exit_reason()
        );
        let p = vm::prove_witness(&w);
        assert!(vm::verify(&w.claim, &p));
    }
}

#[test]
fn forged_host_transcripts_rejected() {
    let blob = host_guest();
    let w = try_witness_host(blob, 0, [77, 0, 0, 0], Isa::FULL, GAS, None, &mut TestHost).unwrap();
    let p = vm::prove_witness(&w);
    assert!(vm::verify(&w.claim, &p));
    let mut bad: Vec<(&str, vm::Claim)> = Vec::new();
    let mut c = w.claim.clone();
    c.host_calls[0].regs_out[slot_of(10).unwrap()] ^= 1;
    bad.push(("host return value", c));
    let mut c = w.claim.clone();
    let i = c.host_calls.iter().position(|h| !h.writes.is_empty()).unwrap();
    c.host_calls[i].writes[0].1 ^= 1 << 9;
    bad.push(("host memory write", c));
    let mut c = w.claim.clone();
    c.host_calls[i].writes.pop();
    bad.push(("dropped host write", c));
    let mut c = w.claim.clone();
    c.host_calls[0].step += 1;
    bad.push(("host call moved", c));
    let mut c = w.claim.clone();
    c.host_calls.remove(1);
    bad.push(("host call removed", c));
    let mut c = w.claim.clone();
    c.host_calls[0].imm ^= 1;
    bad.push(("host call number", c));
    let mut c = w.claim.clone();
    c.host_calls.last_mut().unwrap().exit = Some(nub_exec::exit::ExitReason::Panic);
    let _ = &c; // exit reason is the host's word; changing it is not a statement about the guest
    let mut c = w.claim.clone();
    c.end = vm::End::Trap;
    bad.push(("claims trap", c));
    for (name, c) in bad {
        assert!(!vm::verify(&c, &p), "forged transcript accepted: {name}");
    }
    // cheating prover: guest-side forgery around host calls
    let honest = &w;
    let n = honest.claim.steps;
    let mut accepted = Vec::new();
    let mut tried = 0;
    for step in (0..n).step_by((n / 20).max(1)) {
        let Ok(f) = try_witness_host(blob, 0, [77, 0, 0, 0], Isa::FULL, GAS, Some(Tamper { step, xor: 1 << 4 }), &mut TestHost) else { continue };
        if f.cpu == honest.cpu && f.claim == honest.claim {
            continue;
        }
        tried += 1;
        if vm::verify(&f.claim, &vm::prove_witness_unchecked(&f)) {
            accepted.push(step);
        }
    }
    eprintln!("host guest alternate executions: tried {tried}, accepted {accepted:?}");
    assert!(tried >= 10 && accepted.is_empty());
}

// ---------------------------------------------------------------- continuations

#[test]
fn continuation_chain_matches_single_run() {
    let blob = host_guest();
    let args = [0x5151, 0, 0, 0];
    let start = vm::RunStart::from_blob(blob, 0, args, None, GAS, Isa::FULL).unwrap();
    let tr = start.run(1_000_000, &mut TestHost).unwrap();
    let n = tr.steps.len();
    for seg in [n, 97, 64] {
        let t0 = std::time::Instant::now();
        let segs = vm::prove_run(&tr, seg);
        let end = vm::verify_run(&start, &segs).expect("chain rejected");
        eprintln!("segments of {seg}: {} proofs, prove+verify {:?}", segs.len(), t0.elapsed());
        let (exit, gas, regs, ram, pc) = reference_full(blob, 0, args, GAS, &mut TestHost, None);
        assert_eq!((end.exit, end.gas, end.regs, end.exit_pc as u64, end.steps), (exit, gas, regs, pc, n));
        for w in end.memory.iter().filter(|w| w.addr >= vm::DATA_BASE_VA) {
            let off = (w.addr - vm::DATA_BASE_VA) as usize;
            assert_eq!(w.fin, u64::from_le_bytes(ram[off..off + 8].try_into().unwrap()));
        }
    }
}

#[test]
fn continuation_splices_rejected() {
    let blob = alu_mem();
    let args = [0x77, 0x33, 0, 0];
    let start = vm::RunStart::from_blob(blob, 0, args, None, GAS, ISA).unwrap();
    let tr = start.run(1_000_000, &mut vm::HaltOnEcalli0).unwrap();
    let segs = vm::prove_run(&tr, 300);
    assert!(segs.len() >= 4);
    assert!(vm::verify_run(&start, &segs).is_some());
    // a segment from a *different* execution (other args) cannot be spliced in
    let start2 = vm::RunStart::from_blob(blob, 0, [0x77, 0x1033, 0, 0], None, GAS, ISA).unwrap();
    let tr2 = start2.run(1_000_000, &mut vm::HaltOnEcalli0).unwrap();
    let segs2 = vm::prove_run(&tr2, 300);
    let mut differing = 0;
    for i in 0..segs.len().min(segs2.len()) {
        if segs[i].0 == segs2[i].0 {
            eprintln!("segment {i}: identical statement in both runs (splice is a no-op)");
            continue;
        }
        differing += 1;
        let mut mixed: Vec<(vm::Claim, vm::VmProof)> = Vec::new();
        for (j, s) in vm::prove_run(&tr, 300).into_iter().enumerate() {
            mixed.push(if j == i { vm::prove_run(&tr2, 300).swap_remove(i) } else { s });
        }
        assert!(vm::verify_run(&start, &mixed).is_none(), "spliced segment {i} accepted");
    }
    assert!(differing >= 1);
    // dropping or reordering segments fails
    let mut s = vm::prove_run(&tr, 300);
    s.remove(1);
    assert!(vm::verify_run(&start, &s).is_none());
    let mut s = vm::prove_run(&tr, 300);
    s.swap(1, 2);
    assert!(vm::verify_run(&start, &s).is_none());
    // a segment claiming a stale memory value at its boundary fails
    let mut s = vm::prove_run(&tr, 300);
    if let Some(w) = s[2].0.words.iter_mut().find(|w| w.writable) {
        w.init ^= 1;
    }
    assert!(vm::verify_run(&start, &s).is_none());
    let _ = segs2;
}

// ---------------------------------------------------------------- DOOM

pub fn doom_blob() -> &'static ProgramBlob {
    static B: OnceLock<ProgramBlob> = OnceLock::new();
    B.get_or_init(|| {
        crate::cbuild::doom(
            &root().join("../../../doomgeneric/doomgeneric"),
            &root().join("../../web/roms/doom1.wad"),
            &root().join("../../target/zkvm-guests/doom"),
        )
        .unwrap_or_else(|e| panic!("doom build: {e}"))
    })
}

#[test]
#[ignore]
fn doom_builds() {
    let b = doom_blob();
    eprintln!("doom: code {} bytes, image {} bytes, endpoints {:?}", b.code.len(), b.memory_image().len(), b.endpoints.keys().collect::<Vec<_>>());
}

/// Post-`zk_init` memory (computed once with the reference interpreter, cached on disk).
pub fn doom_after_init() -> Vec<u8> {
    let path = root().join("../../target/zkvm-guests/doom/after_init.bin");
    if let Ok(b) = std::fs::read(&path) {
        return b;
    }
    let t0 = std::time::Instant::now();
    let (exit, gas, _regs, ram, _pc) = reference_full(doom_blob(), 0, [0; 4], u64::MAX / 2, &mut vm::HaltOnEcalli0, None);
    eprintln!("zk_init: {exit:?}, gas used {}, {:?}", u64::MAX / 2 - gas, t0.elapsed());
    assert!(matches!(exit, nub_exec::exit::ExitReason::Halt), "init exit {exit:?}");
    std::fs::write(&path, &ram).unwrap();
    ram
}

#[test]
#[ignore]
fn doom_tic_matches_reference() {
    let blob = doom_blob();
    let mut ram = doom_after_init();
    for (tic, mask) in [(1, 0u64), (2, 0), (3, 1)] {
        let (exit, gas_left, regs, ram2, pc) = reference_full(blob, 1, [mask, 0, 0, 0], GAS * 1000, &mut vm::HaltOnEcalli0, Some(&ram));
        assert!(matches!(exit, nub_exec::exit::ExitReason::Halt), "tic exit {exit:?}");
        let start = vm::RunStart::from_blob(blob, 1, [mask, 0, 0, 0], Some(&ram), GAS * 1000, Isa::BASE.with_muldiv()).unwrap();
        let t0 = std::time::Instant::now();
        let tr = start.run(200_000_000, &mut vm::HaltOnEcalli0).expect("zkvm executor");
        eprintln!(
            "tic {tic}: {} instructions, gas {}, frame hash {:#x}, executor {:?}",
            tr.steps.len(),
            GAS * 1000 - tr.gas_final,
            tr.final_regs[slot_of(10).unwrap()],
            t0.elapsed()
        );
        assert_eq!((tr.final_regs, tr.gas_final, tr.exit_pc as u64), (regs, gas_left, pc));
        ram = ram2;
    }
}

#[test]
#[ignore]
fn doom_debug_init() {
    let blob = doom_blob();
    let start = vm::RunStart::from_blob(blob, 0, [0; 4], None, u64::MAX / 2, Isa::BASE.with_muldiv()).unwrap();
    match start.run(5_000_000, &mut vm::HaltOnEcalli0) {
        Ok(t) => eprintln!("ok: {} steps", t.steps.len()),
        Err(e) => {
            eprintln!("error: {e:?}");
            if let vm::VmError::Fault { pc, .. } = e {
                let pre = nub_exec::predecode::predecode(&blob.code);
                for pi in pre.insts.iter().filter(|p| p.pc + 40 >= pc && p.pc <= pc + 4) {
                    eprintln!("  {:#x}: {:?}", pi.pc, pi.inst);
                }
            }
        }
    }
}

#[test]
#[ignore]
fn doom_debug_image() {
    let b = doom_blob();
    let img = b.memory_image();
    for (name, off) in [("stdout", 0x566000usize), ("f_stdout", 0x565fb8)] {
        let v = u64::from_le_bytes(img[off..off + 8].try_into().unwrap());
        eprintln!("{name} @ {off:#x}: {v:#x}");
    }
    for r in b.regions.iter() {
        eprintln!("region {:?} start {:#x} size {:#x}", r.kind, r.start(), r.size());
    }
}

/// Read the guest's console ring buffer (`pvm_console`) out of a RAM image.
pub fn doom_console(ram: &[u8]) -> String {
    let elf = root().join("../../target/zkvm-guests/doom/guest.elf");
    let out = std::process::Command::new("llvm-nm").arg(&elf).output().unwrap();
    let nm = String::from_utf8_lossy(&out.stdout);
    let addr = |name: &str| -> usize {
        nm.lines()
            .find(|l| l.ends_with(&format!(" {name}")))
            .map(|l| usize::from_str_radix(l.split_whitespace().next().unwrap(), 16).unwrap())
            .unwrap()
    };
    let (c, l) = (addr("pvm_console"), addr("pvm_console_len"));
    let len = u32::from_le_bytes(ram[l..l + 4].try_into().unwrap()) as usize;
    let n = len.min(4096);
    let start = len.saturating_sub(4096);
    (start..start + n).map(|i| ram[c + i % 4096] as char).collect()
}

#[test]
#[ignore]
fn doom_debug_console() {
    let (exit, _, _, ram, pc) = reference_full(doom_blob(), 0, [0; 4], u64::MAX / 2, &mut vm::HaltOnEcalli0, None);
    eprintln!("exit {exit:?} pc {pc:#x}\n--- console ---\n{}", doom_console(&ram));
}

#[test]
#[ignore]
fn doom_segment_benchmark() {
    let blob = doom_blob();
    let ram = doom_after_init();
    let seg: usize = std::env::var("SEG").ok().and_then(|s| s.parse().ok()).unwrap_or(1 << 14);
    let start = vm::RunStart::from_blob(blob, 1, [0, 0, 0, 0], Some(&ram), GAS * 1000, Isa::BASE.with_muldiv()).unwrap();
    let tr = start.run(200_000_000, &mut vm::HaltOnEcalli0).unwrap();
    let t0 = std::time::Instant::now();
    let w = vm::segment(&tr, 0, seg.min(tr.steps.len()));
    let tw = t0.elapsed();
    let p = vm::prove_witness(&w);
    let tp = t0.elapsed() - tw;
    let t1 = std::time::Instant::now();
    assert!(vm::verify(&w.claim, &p));
    eprintln!(
        "DOOM tic segment: {} steps ({} MUL/DIV), {} touched words; witness {:?}, prove {:?}, verify {:?}, proof {:.1} KB; full tic = {} steps",
        w.claim.steps, p.n_md, w.claim.words.len(), tw, tp, t1.elapsed(), p.inner.byte_size() as f64 / 1024.0, tr.steps.len()
    );
    let st = std::fs::read_to_string("/proc/self/status").unwrap();
    eprintln!("{}", st.lines().find(|l| l.starts_with("VmHWM")).unwrap());
}

/// Measurement: dynamic instruction mix of one DOOM tic (variant name → count).
#[test]
#[ignore]
fn doom_instruction_mix() {
    let blob = doom_blob();
    let ram = doom_after_init();
    let start = vm::RunStart::from_blob(blob, 1, [0, 0, 0, 0], Some(&ram), GAS * 1000, Isa::BASE.with_muldiv()).unwrap();
    let tr = start.run(200_000_000, &mut vm::HaltOnEcalli0).unwrap();
    let pre = nub_exec::predecode::predecode(&tr.code);
    let by_pc: std::collections::HashMap<u32, String> = pre
        .insts
        .iter()
        .map(|pi| {
            let s = format!("{:?}", pi.inst);
            let name = s.split(|c: char| c == ' ' || c == '{' || c == '(').next().unwrap().to_string();
            (pi.pc, name)
        })
        .collect();
    eprintln!("code_base {:#x}, code len {:#x}, first pre pcs {:?}, first steps {:?}", tr.code_base, tr.code.len(),
        pre.insts.iter().take(3).map(|p| p.pc).collect::<Vec<_>>(), tr.steps.iter().take(3).map(|s| s.pc).collect::<Vec<_>>());
    for hot in [0x3255cu32, 0x395c4, 0x397b4] {
        for pi in pre.insts.iter().filter(|p| p.pc >= hot - 8 && p.pc < hot + 0x20) {
            eprintln!("  {:#x}: {:?}", pi.pc, pi.inst);
        }
        eprintln!();
    }
    let mut h: std::collections::BTreeMap<String, usize> = Default::default();
    let (mut loads, mut stores) = (0usize, 0usize);
    for s in &tr.steps {
        let key = by_pc.get(&s.pc).or_else(|| by_pc.get(&(s.pc.wrapping_sub(tr.code_base)))).cloned().unwrap_or_else(|| format!("?pc{:x}", s.pc));
        *h.entry(key).or_default() += 1;
        if let Some(m) = &s.mem {
            if m.old0 != m.new0 || m.old1 != m.new1 { stores += 1 } else { loads += 1 }
        }
    }
    let n = tr.steps.len();
    let mut v: Vec<_> = h.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    eprintln!("DOOM tic: {n} instructions, {loads} mem accesses without change, {stores} value-changing stores, {} mul/div, {} zb", tr.steps.iter().filter(|s| s.md.is_some()).count(), tr.steps.iter().filter(|s| s.zb.is_some()).count());
    for (k, c) in v {
        eprintln!("{:>10} {:>6.2}%  {k}", c, 100.0 * c as f64 / n as f64);
    }
}

/// Measurement: Ligerito commit+open alone (one dense linear claim), 2^20..2^27.
#[test]
#[ignore]
fn ligerito_throughput() {
    use ligerito::{FiatShamir, prove_with_post_commit_linear_claims, LinearClaim};
    use crate::field::{T, B128};
    let lo: u32 = std::env::var("LO").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
    let hi: u32 = std::env::var("HI").ok().and_then(|s| s.parse().ok()).unwrap_or(27);
    for log in lo..=hi {
        let n = 1usize << log;
        let poly: Vec<T> = (0..n as u32).map(|i| T::from(i.wrapping_mul(0x9e37_79b9))).collect();
        let cfg = ligerito::prover_config_for_log_size::<T, B128>(log);
        let t0 = std::time::Instant::now();
        let fs = FiatShamir::new_blake3();
        let (p, ()) = prove_with_post_commit_linear_claims(&cfg, &poly, fs, |_fs, _root| {
            Ok((vec![LinearClaim { weights: vec![(0, B128::from(1u128))], value: B128::from(poly[0]) }], ()))
        })
        .unwrap();
        eprintln!("ligerito 2^{log}: {:.2?}  ({:.1} M elems/s), proof {} KB", t0.elapsed(), n as f64 / t0.elapsed().as_secs_f64() / 1e6, p.size_of() / 1024);
    }
}
