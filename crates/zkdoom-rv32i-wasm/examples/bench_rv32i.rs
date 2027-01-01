//! Native verification & benchmark runner for pure RV32I DOOM on `ligerito-vm`.

use std::path::PathBuf;
use zkdoom_rv32i_wasm::{LigeritoVmDoom, LigeritoVmLogicProver};

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let doom_elf = std::fs::read(root.join("web/roms/doom_rv32i.elf")).expect("read doom_rv32i.elf");
    let wad = std::fs::read(root.join("web/roms/doom1.wad")).expect("read doom1.wad");
    let logic_elf =
        std::fs::read(root.join("web/roms/doom_logic_rv32i.elf")).expect("read doom_logic_rv32i.elf");

    println!("=== Real 1993 DOOM (doomgeneric + doom1.wad) on ligerito-vm FastMachine (RV32I) ===");
    let mut doom = LigeritoVmDoom::new_inner(&doom_elf, &wad).expect("LigeritoVmDoom::new");
    println!(
        "init: {:.1} ms | {} instrs | {:.0} cycles | {:.0} gas | {}x{}",
        doom.init_ms, doom.code_instrs, doom.init_cycles, doom.init_gas, doom.width, doom.height
    );
    let con = doom.console_tail();
    if !con.is_empty() {
        let lines: Vec<&str> = con.lines().rev().take(6).collect();
        for l in lines.into_iter().rev() {
            println!("  [con] {l}");
        }
    }

    // 10 title screen tics
    let mut title_ms = Vec::new();
    let mut title_cycles = 0.0;
    let mut title_gas = 0.0;
    for _ in 0..10 {
        let s = doom.tick_inner(0).expect("title tick");
        title_ms.push(s.ms);
        title_cycles += s.cycles;
        title_gas += s.gas;
    }
    let title_avg_ms = title_ms.iter().sum::<f64>() / title_ms.len() as f64;
    let title_avg_cyc = title_cycles / title_ms.len() as f64;
    println!(
        "title (10 tics): avg={title_avg_ms:.2} ms ({:.2} FPS) | avg_cycles={title_avg_cyc:.0} | avg_gas={:.0} | {:.2} MIPS",
        1000.0 / title_avg_ms,
        title_gas / title_ms.len() as f64,
        title_avg_cyc / (title_avg_ms * 1000.0)
    );

    // Enter E1M1 Hangar via 4x ENTER sequence (matching prove_doom_tic.rs)
    const ENTER: u32 = 1 << 8;
    const FWD: u32 = 1 << 0;
    const RIGHT: u32 = 1 << 3;
    for _ in 0..4 {
        doom.tick_inner(ENTER).expect("enter");
        for _ in 0..4 {
            doom.tick_inner(0).expect("wait");
        }
    }

    let mut game_ms = Vec::new();
    let mut game_cycles = 0.0;
    let mut game_gas = 0.0;
    let mut game_alu = 0.0;
    let mut game_branch = 0.0;
    let mut game_ram = 0.0;
    let mut game_md = 0.0;
    let mut last_hash = 0u32;
    for i in 0..20 {
        let mask = if i % 4 < 2 { FWD } else { FWD | RIGHT };
        let s = doom.tick_inner(mask).expect("gameplay tick");
        game_ms.push(s.ms);
        game_cycles += s.cycles;
        game_gas += s.gas;
        game_alu += s.alu_gas;
        game_branch += s.branch_gas;
        game_ram += s.ram_gas;
        game_md += s.muldiv_gas;
        last_hash = s.frame_hash;
    }
    let game_avg_ms = game_ms.iter().sum::<f64>() / game_ms.len() as f64;
    let game_avg_cyc = game_cycles / game_ms.len() as f64;
    let game_avg_gas = game_gas / game_ms.len() as f64;
    let min_ms = game_ms.iter().copied().fold(f64::INFINITY, f64::min);
    let max_ms = game_ms.iter().copied().fold(0.0, f64::max);
    println!(
        "E1M1 gameplay (20 tics): avg={game_avg_ms:.2} ms (min={min_ms:.2}, max={max_ms:.2}) | {:.2} FPS | avg_cycles={game_avg_cyc:.0} | avg_gas={game_avg_gas:.0} ({:.3} g/cyc) | ALU={:.1}% BR={:.1}% RAM={:.1}% M={:.1}% | {:.2} MIPS | hash={last_hash:#010x}",
        1000.0 / game_avg_ms,
        game_avg_gas / game_avg_cyc,
        100.0 * game_alu / game_gas,
        100.0 * game_branch / game_gas,
        100.0 * game_ram / game_gas,
        100.0 * game_md / game_gas,
        game_avg_cyc / (game_avg_ms * 1000.0)
    );
    let oog = doom
        .tick_with_gas_limit_inner(FWD, 1_000_000)
        .expect("oog check");
    assert!(oog.out_of_gas && oog.gas <= 1_000_000.0);
    println!(
        "OOG check (limit=1_000_000): out_of_gas={} stopped_at={:.0} gas ({:.0} cycles) | RAM cleanly restored",
        oog.out_of_gas, oog.gas, oog.cycles
    );

    // Dump PPM for quick sanity check (non-blank framebuffer)
    let rgba = doom.rgba_slice();
    let non_black = rgba.chunks_exact(4).filter(|p| p[0] | p[1] | p[2] != 0).count();
    let mut ppm = format!("P6\n{} {}\n255\n", doom.width, doom.height).into_bytes();
    for p in rgba.chunks_exact(4) {
        ppm.extend_from_slice(&p[..3]);
    }
    let ppm_path = root.join("target/rv32i-guests/doom/e1m1_rv32i.ppm");
    std::fs::write(&ppm_path, ppm).expect("write ppm");
    println!("framebuffer: {non_black}/{} non-black pixels -> {}", doom.width * doom.height, ppm_path.display());

    println!("\n=== Freestanding DOOM logic (doom_logic_rv32i.elf, RV32IM) BitZ-native proving ===");
    let mut logic = LigeritoVmLogicProver::new_inner(&logic_elf).expect("logic init");
    let (raw_cyc, raw_gas, hash0) = logic.measure_cycles(FWD | RIGHT).expect("measure");
    println!("measured 1 tic: {raw_cyc} RV32IM cycles | {raw_gas} gas | hash={hash0:#010x}");

    for (policy_name, exp) in [("Release100", true), ("Release128", false)] {
        let s = logic
            .step_and_prove_inner(FWD | RIGHT, false, exp)
            .expect("step_and_prove");
        println!(
            "prove_vm_bitz ({policy_name}): ok={} cycles={}/{} gas={} instrs={} log=({},{}) proof={:.1} KiB prove={:.1} ms verify={:.1} ms hash={:#010x} pos=({},{}) ang={}",
            s.ok,
            s.cycles,
            s.num_cycles_padded,
            s.gas_used,
            s.num_instrs,
            s.log1,
            s.log2,
            s.proof_bytes as f64 / 1024.0,
            s.prove_ms,
            s.verify_ms,
            s.state_hash,
            s.px,
            s.py,
            s.angle
        );
        assert!(s.ok, "proof must verify!");
    }

    println!("\n=== Batching & Code-Rate Sweep (Release128, BitZ-native RV32IM) ===");
    for (tics, rate) in [(1u32, 3u32), (1, 1), (6, 1), (12, 1), (24, 1)] {
        let s = logic
            .step_and_prove_batch_inner(FWD | RIGHT, tics, false, false, rate)
            .expect("batch prove");
        let kb = s.proof_bytes as f64 / 1024.0;
        let proved_fps = (s.tics_proved as f64) / (s.prove_ms / 1000.0);
        println!(
            "batch={:>2}t rate=1/{} | ok={} cyc={:>5}/{:>5} log=({},{}) | size={:>6.1} KiB ({:>5.1} K/t) | prove={:>7.1} ms verify={:>5.1} ms | proved_fps={:>5.2}",
            s.tics_proved,
            1 << s.log_inv_rate,
            s.ok,
            s.cycles,
            s.num_cycles_padded,
            s.log1,
            s.log2,
            kb,
            kb / s.tics_proved as f64,
            s.prove_ms,
            s.verify_ms,
            proved_fps
        );
        assert!(s.ok, "batch proof must verify!");
    }
}
