//! zkDOOM End-to-End Demo & Benchmark (`zkJAM` stack prototype):
//!
//! 1. Compiles freestanding C 16.16 fixed-point DOOM engine (`guests/doom_tic.c`) to RV64EM ELF
//!    via `clang` + `ld.lld` and links it into an Alley OS PVM2 `ProgramBlob` via `nub_linker`.
//! 2. Executes both pure game-logic (`endpoint 0`) and game-logic + 64×24 DDA raycast renderer
//!    (`endpoint 1`) on `pvm2-trace` AND cross-checks final registers + RAM bit-for-bit against
//!    Alley's official `nub_exec::interp::Interpreter::run`.
//! 3. Proves every frame with `pvm2-prover` (`ligerito` v0.9.0 BLAKE3 PCS + `GF(2^128)` offline
//!    memory checking + boundary evaluation proofs) and signs each frame checkpoint with 16-way
//!    SIMD BLAKE3 `ligerito-wots` (`272 B`).
//! 4. Verifies every Ligerito proof (~1 ms) + WOTS+C receipt (~25 µs) and prints the proved ASCII
//!    DOOM viewport directly from verified PVM2 RAM.

use std::path::PathBuf;
use std::time::Instant;

use ligerito_wots::{Domain, WotsKeyPair};
use pvm2_prover::{FrameReceipt, Pvm2Prover, verify_proof_with_code};
use pvm2_trace::{PvmExitReason, compile_c_to_pvm2, execute_and_trace, execute_reference};

const FB_W: usize = 80;
const FB_H: usize = 48;

fn shade_char(code: u8) -> char {
    match code {
        0 => ' ',
        1 => '.',
        2..=3 => ':',
        4..=5 => '+',
        6 => '*',
        7 => '#',
        10..=15 => '%',
        20..=25 => 'E',
        30..=31 => 'M',
        40 => '!',
        _ => '@',
    }
}

fn render_ascii(fb: &[u8]) {
    println!("+{}+", "-".repeat(FB_W));
    for y in (0..FB_H).step_by(2) {
        print!("|");
        for x in 0..FB_W {
            print!("{}", shade_char(fb[y * FB_W + x]));
        }
        println!("|");
    }
    println!("+{}+", "-".repeat(FB_W));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let c_src = repo_root.join("guests/doom_tic.c");
    let build_dir = repo_root.join("target/pvm2-guest");

    println!("================================================================");
    println!("  zkDOOM / zkJAM Prototype — Alley PVM2 + Ligerito + WOTS+C");
    println!("================================================================");
    println!("  WOTS+C SIMD backend : {}", ligerito_wots::active_backend_name());

    let t_cc = Instant::now();
    let blob = compile_c_to_pvm2(&c_src, &build_dir)?;
    let nubp_path = repo_root.join("guests/doom_tic.nubp");
    std::fs::write(&nubp_path, blob.to_bytes())?;
    println!(
        "  Compiled guest PVM2 : {} bytes code, {} endpoints -> {} ({:.1} ms)",
        blob.code.len(),
        blob.endpoints.len(),
        nubp_path.display(),
        t_cc.elapsed().as_secs_f64() * 1e3,
    );
    // Pre-warm Ligerito Reed-Solomon prover config once (2^20 = 4 MB trace)
    let mut prover = Pvm2Prover::new();
    let t_warm = Instant::now();
    let _ = prover.config_for(20);
    println!(
        "  Precomputed 2^20 RS : {:.1} ms (one-time startup)",
        t_warm.elapsed().as_secs_f64() * 1e3,
    );
    println!();

    // Input script: walk forward, turn right, fire pistol, walk forward
    let input_script: u64 = 0x01 | (0x09 << 8) | (0x11 << 16) | (0x05 << 24);

    // -----------------------------------------------------------------------
    // 1. Pure DOOM Game-Logic Tic (`endpoint 0`: 10 tics of G_Ticker)
    // -----------------------------------------------------------------------
    println!("--- [1] Pure Game-Logic Tic (`endpoint 0`: 10 G_Ticker tics) ---");
    let t_exec = Instant::now();
    let trace_logic = execute_and_trace(&blob, 0, [10, input_script, 0, 0], None, 500_000)?;
    let dt_exec = t_exec.elapsed();

    // Cross-check bit-for-bit against official Alley `nub_exec::interp::Interpreter::run`!
    let (ref_exit, ref_regs, ref_ret, ref_ram) =
        execute_reference(&blob, 0, [10, input_script, 0, 0], None, 100_000_000)?;
    assert_eq!(trace_logic.exit_reason, PvmExitReason::Halt);
    assert_eq!(ref_exit, PvmExitReason::Halt);
    assert_eq!(trace_logic.return_value, ref_ret, "return_value mismatch vs nub-exec!");
    assert_eq!(trace_logic.final_regs, ref_regs, "final_regs mismatch vs nub-exec!");
    assert_eq!(trace_logic.final_ram, ref_ram, "final_ram mismatch vs nub-exec!");

    let proof_logic = prover.prove_trace(&trace_logic)?;
    let t_ver = Instant::now();
    assert!(
        verify_proof_with_code(&proof_logic, &blob.code),
        "Ligerito proof failed verification!"
    );
    let dt_ver = t_ver.elapsed();

    let kp0 = WotsKeyPair::derive(&[0x42u8; 32], Domain::new([0xD0; 16], 0));
    let t_wots_s = Instant::now();
    let receipt0 = FrameReceipt::sign(&kp0, 0, &proof_logic);
    let dt_wots_s = t_wots_s.elapsed();
    let t_wots_v = Instant::now();
    assert!(receipt0.verify(&proof_logic));
    let dt_wots_v = t_wots_v.elapsed();

    println!(
        "  PVM2 execution      : {} cycles ({} mem ops, {} touched words) in {:.3} ms [bit-exact vs nub-exec!]",
        trace_logic.steps.len(),
        trace_logic.mem_events.len(),
        trace_logic.init_words.len(),
        dt_exec.as_secs_f64() * 1e3,
    );
    println!(
        "  Trace poly size     : 2^{} BinaryElem32 elements ({:.1} KB trace)",
        proof_logic.statement.log_size,
        ((1usize << proof_logic.statement.log_size) * 4) as f64 / 1024.0,
    );
    println!(
        "  Prover breakdown    : pack {:.2} ms | GF(2^128) mem {:.2} ms | PC-ZC {:.2} ms | Ligerito {:.2} ms | total {:.2} ms",
        proof_logic.trace_pack_us as f64 / 1e3,
        proof_logic.mem_check_us as f64 / 1e3,
        proof_logic.zerocheck_us as f64 / 1e3,
        proof_logic.ligerito_prove_us as f64 / 1e3,
        (proof_logic.trace_pack_us
            + proof_logic.mem_check_us
            + proof_logic.zerocheck_us
            + proof_logic.ligerito_prove_us) as f64
            / 1e3,
    );
    println!(
        "  Verify + WOTS+C     : Ligerito verify {:.3} ms ({:.1} KB proof) | WOTS+C sign {:.1} us / verify {:.1} us (272 B)",
        dt_ver.as_secs_f64() * 1e3,
        proof_logic.ligerito_proof_bytes() as f64 / 1024.0,
        dt_wots_s.as_secs_f64() * 1e6,
        dt_wots_v.as_secs_f64() * 1e6,
    );
    println!(
        "  State checksum      : tic={} hash=0x{:08x}",
        trace_logic.return_value >> 32,
        trace_logic.return_value & 0xffff_ffff,
    );
    println!();

    // -----------------------------------------------------------------------
    // 2. Full zkDOOM Frame (`endpoint 1`: G_Ticker + 64x24 Fixed-Point Raycaster)
    // -----------------------------------------------------------------------
    println!("--- [2] Full zkDOOM Frame (`endpoint 1`: G_Ticker + 64x24 Software Raycaster) ---");
    let t_exec_r = Instant::now();
    let trace_render = execute_and_trace(&blob, 1, [6, input_script, 0, 0], None, 2_000_000)?;
    let dt_exec_r = t_exec_r.elapsed();

    let (ref_exit_r, ref_regs_r, ref_ret_r, ref_ram_r) =
        execute_reference(&blob, 1, [6, input_script, 0, 0], None, 200_000_000)?;
    assert_eq!(trace_render.exit_reason, PvmExitReason::Halt);
    assert_eq!(ref_exit_r, PvmExitReason::Halt);
    assert_eq!(trace_render.return_value, ref_ret_r);
    assert_eq!(trace_render.final_regs, ref_regs_r);
    assert_eq!(trace_render.final_ram, ref_ram_r);

    let proof_render = prover.prove_trace(&trace_render)?;
    let t_ver_r = Instant::now();
    assert!(
        verify_proof_with_code(&proof_render, &blob.code),
        "Ligerito render proof failed verification!"
    );
    let dt_ver_r = t_ver_r.elapsed();

    let kp1 = WotsKeyPair::derive(&[0x42u8; 32], Domain::new([0xD0; 16], 1));
    let receipt1 = FrameReceipt::sign(&kp1, 1, &proof_render);
    assert!(receipt1.verify(&proof_render));

    // Measure 10-frame real-time steady-state zkDOOM stream (execute + prove + WOTS+C sign + verify)
    let mut best_frame_ms = f64::MAX;
    let mut sum_frame_ms = 0.0f64;
    let mut best_verify_ms = f64::MAX;
    for f in 1..=10u64 {
        let t_f = Instant::now();
        let tr = execute_and_trace(&blob, 1, [f, input_script, 0, 0], None, 2_000_000)?;
        let pr = prover.prove_trace(&tr)?;
        let kp = WotsKeyPair::derive(&[0x42u8; 32], Domain::new([0xD0; 16], 10 + f));
        let rc = FrameReceipt::sign(&kp, 10 + f, &pr);
        let f_ms = t_f.elapsed().as_secs_f64() * 1e3;
        best_frame_ms = best_frame_ms.min(f_ms);
        sum_frame_ms += f_ms;

        let tv = Instant::now();
        assert!(verify_proof_with_code(&pr, &blob.code));
        assert!(rc.verify(&pr));
        best_verify_ms = best_verify_ms.min(tv.elapsed().as_secs_f64() * 1e3);
    }

    let total_prove_ms = (proof_render.trace_pack_us
        + proof_render.mem_check_us
        + proof_render.zerocheck_us
        + proof_render.ligerito_prove_us) as f64
        / 1e3;
    let fps = 1000.0 / (sum_frame_ms / 10.0);

    println!(
        "  PVM2 execution      : {} cycles ({} mem ops, {} touched words) in {:.3} ms [bit-exact vs nub-exec!]",
        trace_render.steps.len(),
        trace_render.mem_events.len(),
        trace_render.init_words.len(),
        dt_exec_r.as_secs_f64() * 1e3,
    );
    println!(
        "  Trace poly size     : 2^{} BinaryElem32 elements ({:.1} MB trace)",
        proof_render.statement.log_size,
        ((1usize << proof_render.statement.log_size) * 4) as f64 / (1024.0 * 1024.0),
    );
    println!(
        "  Prover breakdown    : pack {:.2} ms | GF(2^128) mem {:.2} ms | PC-ZC {:.2} ms | Ligerito {:.2} ms | total {:.2} ms",
        proof_render.trace_pack_us as f64 / 1e3,
        proof_render.mem_check_us as f64 / 1e3,
        proof_render.zerocheck_us as f64 / 1e3,
        proof_render.ligerito_prove_us as f64 / 1e3,
        total_prove_ms,
    );
    println!(
        "  10-frame live stream: min = {:.2} ms | avg = {:.2} ms ({:.1} FPS!) | verify = {:.3} ms ({:.1} KB total + 272 B WOTS+C)",
        best_frame_ms,
        sum_frame_ms / 10.0,
        fps,
        best_verify_ms,
        proof_render.total_proof_bytes() as f64 / 1024.0,
    );
    let _ = dt_ver_r;

    print!("  Top PVM2 opcodes    :");
    for (op, cnt) in trace_render.top_opcodes(8) {
        print!(" {}={}", op.name(), cnt);
    }
    println!();
    println!();

    // Extract proved 80x48 framebuffer straight from verified PVM2 RAM and display it!
    let fb_addr = trace_render.return_value as u32;
    let fb = trace_render
        .read_final_ram(fb_addr, FB_W * FB_H)
        .expect("framebuffer address inside PVM2 RAM");
    println!("  Proved zkDOOM Frame (80x48 fixed-point raycast from verified PVM2 RAM @ {fb_addr:#x}):");
    render_ascii(fb);

    // Quick verification of stateful interactive endpoints (2=init, 3=step_logic, 4=step_render)
    let tr_init = execute_and_trace(&blob, 2, [0, 0, 0, 0], None, 2_000_000)?;
    let tr_step_logic =
        execute_and_trace(&blob, 3, [0x11, 0, 0, 0], Some(&tr_init.final_ram), 500_000)?;
    let tr_step_render = execute_and_trace(
        &blob,
        4,
        [0x01, 0, 0, 0],
        Some(&tr_step_logic.final_ram),
        2_000_000,
    )?;
    let pr_logic = prover.prove_trace(&tr_step_logic)?;
    let pr_render = prover.prove_trace(&tr_step_render)?;
    assert!(verify_proof_with_code(&pr_logic, &blob.code));
    assert!(verify_proof_with_code(&pr_render, &blob.code));
    println!(
        "\n--- [3] Stateful Interactive Endpoints (for Browser WASM) ---"
    );
    println!(
        "  step_logic  (ep 3): {} cycles -> 2^{} trace | prove {:.2} ms | proof {:.1} KB",
        tr_step_logic.steps.len(),
        pr_logic.statement.log_size,
        (pr_logic.trace_pack_us + pr_logic.mem_check_us + pr_logic.zerocheck_us + pr_logic.ligerito_prove_us) as f64 / 1e3,
        pr_logic.total_proof_bytes() as f64 / 1024.0,
    );
    println!(
        "  step_render (ep 4): {} cycles -> 2^{} trace | prove {:.2} ms | proof {:.1} KB",
        tr_step_render.steps.len(),
        pr_render.statement.log_size,
        (pr_render.trace_pack_us + pr_render.mem_check_us + pr_render.zerocheck_us + pr_render.ligerito_prove_us) as f64 / 1e3,
        pr_render.total_proof_bytes() as f64 / 1024.0,
    );

    Ok(())
}
