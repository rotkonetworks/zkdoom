//! Prove one DOOM tic end to end on the PVM2 zkVM.
//!
//!   cargo run --release -p pvm2-zkvm --example prove_doom_tic -- [warm_tics] [seg_steps] [keymask] [game]
//!
//! With `game` as the 4th argument, the warm-up tics first press ENTER four times
//! (title → menu → New Game → episode → skill) so the proven tic is in-level gameplay,
//! then hold `keymask` for the remaining warm-up tics. Frames are written as PNG next to
//! the build for inspection (`frame_before.png`, `frame_proven.png`).
//!
//! 1. builds doomgeneric for PVM2, runs `zk_init` + `warm_tics` tics on nub-exec's reference
//!    interpreter to get a public starting state (memory image);
//! 2. runs the next tic in the zkVM executor, cuts it into segments, proves every segment;
//! 3. verifies the whole chain from the public starting state and checks the proven final
//!    state (registers, frame hash, gas, every memory word) against nub-exec.

use std::path::PathBuf;
use std::time::Instant;

use pvm2_zkvm::micro::{Isa, slot_of};
use pvm2_zkvm::vm::{self, HaltOnEcalli0, RunStart};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let warm: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let seg: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1 << 15);
    // the CPU table needs steps + 2 rows; a power-of-two segment would double the table
    let seg = if seg.is_power_of_two() { seg - 2 } else { seg };
    let mask: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1); // forward
    let game = args.get(4).map(|s| s == "game").unwrap_or(false);
    const ENTER: u64 = 1 << 8;
    // tic-by-tic input before the proven tic
    let script: Vec<u64> = if game {
        let mut v = Vec::new();
        for _ in 0..4 {
            v.extend([ENTER, 0, 0, 0, 0]);
        }
        while v.len() < warm {
            v.push(mask);
        }
        v
    } else {
        vec![mask; warm]
    };
    let warm = script.len();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let gas = 1u64 << 40;

    let blob = pvm2_zkvm::cbuild::doom(
        &root.join("../../../doomgeneric/doomgeneric"),
        &root.join("../../web/roms/doom1.wad"),
        &root.join("../../target/zkvm-guests/doom"),
    )
    .expect("build doom");
    eprintln!("doom: {} bytes code, {} bytes memory", blob.code.len(), blob.memory_image().len());

    let t = Instant::now();
    let (exit, _, init_regs, mut ram, _) = pvm2_zkvm::reference::run(&blob, 0, [0; 4], gas, &mut HaltOnEcalli0, None);
    assert!(matches!(exit, nub_exec::exit::ExitReason::Halt), "init: {exit:?}");
    let fb = init_regs[slot_of(10).unwrap()] as u32;
    let out_dir = root.join("../../target/zkvm-guests/doom");
    for &m in &script {
        let (exit, _, _, r, _) = pvm2_zkvm::reference::run(&blob, 1, [m, 0, 0, 0], gas, &mut HaltOnEcalli0, Some(&ram));
        assert!(matches!(exit, nub_exec::exit::ExitReason::Halt));
        ram = r;
    }
    eprintln!("public starting state: zk_init + {warm} tics ({:?})", t.elapsed());
    dump_frame(&ram, fb, &out_dir.join("frame_before.png"));

    let isa = Isa { muldiv: true, bitmanip: false };
    let start = RunStart::from_blob(&blob, 1, [mask, 0, 0, 0], Some(&ram), gas, isa).unwrap();
    let t = Instant::now();
    let tr = start.run(50_000_000, &mut HaltOnEcalli0).expect("zkvm run");
    let n = tr.steps.len();
    eprintln!("tic: {n} instructions, {} segments of {seg} ({:?})", n.div_ceil(seg), t.elapsed());
    if std::env::var_os("DRY").is_some() {
        let (_, _, _, rram, _) = pvm2_zkvm::reference::run(&blob, 1, [mask, 0, 0, 0], gas, &mut HaltOnEcalli0, Some(&ram));
        dump_frame(&rram, fb, &out_dir.join("frame_proven.png"));
        let pre = nub_exec::predecode::predecode(&tr.code);
        let name: std::collections::HashMap<u32, String> = pre.insts.iter()
            .map(|pi| (pi.pc, format!("{:?}", pi.inst).split([' ', '{', '(']).next().unwrap().to_string())).collect();
        let mut by_pc: std::collections::HashMap<u32, usize> = Default::default();
        let mut by_op: std::collections::HashMap<String, usize> = Default::default();
        for st in &tr.steps {
            *by_pc.entry(st.pc).or_default() += 1;
            *by_op.entry(name.get(&st.pc).cloned().unwrap_or_default()).or_default() += 1;
        }
        let mut ops: Vec<_> = by_op.into_iter().collect();
        ops.sort_by(|a, b| b.1.cmp(&a.1));
        let line: Vec<String> = ops.iter().take(14).map(|(k, c)| format!("{k} {:.1}%", 100.0 * *c as f64 / n as f64)).collect();
        eprintln!("mix: {}", line.join(", "));
        eprintln!("mem accesses {:.1}%, mul/div {:.1}%", 100.0 * tr.steps.iter().filter(|s| s.mem.is_some()).count() as f64 / n as f64,
            100.0 * tr.steps.iter().filter(|s| s.md.is_some()).count() as f64 / n as f64);
        let mut pcs: Vec<_> = by_pc.into_iter().collect();
        pcs.sort_by(|a, b| b.1.cmp(&a.1));
        let hot: usize = pcs.iter().take(64).map(|x| x.1).sum();
        eprintln!("hottest 64 static instructions = {:.1}% of the tic", 100.0 * hot as f64 / n as f64);
        return;
    }

    let t = Instant::now();
    let mut segs = Vec::new();
    let mut bytes = 0usize;
    for (i, a) in (0..n).step_by(seg).enumerate() {
        let ts = Instant::now();
        let w = vm::segment(&tr, a, (a + seg).min(n));
        let p = vm::prove_witness(&w);
        bytes += p.inner.byte_size();
        eprintln!("  segment {i}: steps {a}..{} proved in {:?} ({:.0} KB)", (a + seg).min(n), ts.elapsed(), p.inner.byte_size() as f64 / 1024.0);
        segs.push((w.claim, p));
    }
    let tp = t.elapsed();
    let t = Instant::now();
    let end = vm::verify_run(&start, &segs).expect("chain verification failed");
    let tv = t.elapsed();

    let (rexit, rgas, rregs, rram, rpc) = pvm2_zkvm::reference::run(&blob, 1, [mask, 0, 0, 0], gas, &mut HaltOnEcalli0, Some(&ram));
    dump_frame(&rram, fb, &out_dir.join("frame_proven.png"));
    assert_eq!(Some(rexit), Some(end.exit.clone()));
    assert_eq!((end.regs, end.gas, end.exit_pc as u64), (rregs, rgas, rpc));
    for w in end.memory.iter().filter(|w| w.addr >= vm::DATA_BASE_VA) {
        let off = (w.addr - vm::DATA_BASE_VA) as usize;
        assert_eq!(w.fin, u64::from_le_bytes(rram[off..off + 8].try_into().unwrap()), "word {:#x}", w.addr);
    }
    println!(
        "PROVEN: DOOM tic {} (keymask {mask:#x}): {n} PVM2 instructions, {} segments, frame hash {:#018x}, gas {}, \
         prove {:?}, verify {:?}, total proof {:.1} MB — final state identical to nub-exec",
        warm + 1,
        segs.len(),
        end.regs[slot_of(10).unwrap()],
        gas - end.gas,
        tp,
        tv,
        bytes as f64 / (1 << 20) as f64,
    );
    let st = std::fs::read_to_string("/proc/self/status").unwrap();
    println!("{}", st.lines().find(|l| l.starts_with("VmHWM")).unwrap_or(""));
}

/// Writes the 320x200 8-bit framebuffer as a grayscale PNG (via ImageMagick, if present).
fn dump_frame(ram: &[u8], fb: u32, path: &std::path::Path) {
    let off = (fb - vm::DATA_BASE_VA) as usize;
    let Some(px) = ram.get(off..off + 320 * 200) else { return };
    let pgm = path.with_extension("pgm");
    let mut data = b"P5\n320 200\n255\n".to_vec();
    data.extend_from_slice(px);
    if std::fs::write(&pgm, data).is_ok() {
        let _ = std::process::Command::new("magick").arg(&pgm).arg(path).status();
    }
}
