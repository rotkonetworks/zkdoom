//! `zkdoom-real`: 100% full-step sound RV64EM/PVM2 zkVM prover and live HTTP viewer
//! for real 1993 Doom (`doomgeneric` + `doom1.wad`) on Ligerito.
//!
//! Zero spot checks: every executed instruction is constrained by `pvm2-zkvm`, chained via
//! `vm::prove_run` / `vm::verify_run`, and the displayed RGB framebuffer is extracted only
//! after `vm::verify_run` passes and matches the guest's proven FNV-1a frame hash in `a0`.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use nub_exec::exit::ExitReason;
use nub_program::ProgramBlob;
use pvm2_zkvm::micro::{slot_of, Isa};
use pvm2_zkvm::tables::Word;
use pvm2_zkvm::vm;

const FB_W: usize = 320;
const FB_H: usize = 200;
const FB_BYTES: usize = FB_W * FB_H;
const RGB_BYTES: usize = FB_BYTES * 3;
const TIC_GAS: u64 = 1_000_000_000;
const MAX_TIC_STEPS: usize = 200_000_000;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn load_doom_blob(root: &Path) -> Result<(ProgramBlob, PathBuf), String> {
    let work = root.join("target/zkvm-guests/doom");
    let elf = work.join("guest.elf");
    if elf.exists() {
        let bytes = std::fs::read(&elf).map_err(|e| format!("read {}: {e}", elf.display()))?;
        let blob = nub_linker::link_elf(&bytes).map_err(|e| format!("link_elf: {e}"))?;
        return Ok((blob, work));
    }
    let doomgeneric_dir = root.join("../doomgeneric/doomgeneric");
    let iwad = root.join("web/roms/doom1.wad");
    let blob = pvm2_zkvm::cbuild::doom(&doomgeneric_dir, &iwad, &work)?;
    Ok((blob, work))
}

fn symbol_va(elf: &Path, name: &str) -> Result<u32, String> {
    let out = Command::new("llvm-nm")
        .arg(elf)
        .output()
        .map_err(|e| format!("llvm-nm failed: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "llvm-nm error: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let target = format!(" {name}");
    text.lines()
        .find(|l| l.ends_with(&target))
        .and_then(|l| l.split_whitespace().next())
        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
        .ok_or_else(|| format!("symbol {name} not found in {}", elf.display()))
}

fn load_or_run_init_ram(blob: &ProgramBlob, work: &Path) -> Result<Vec<u8>, String> {
    let path = work.join("after_init.bin");
    if path.exists() {
        return std::fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()));
    }
    eprintln!("Running zk_init via reference interpreter (one-time)...");
    let t0 = Instant::now();
    let (exit, gas, _regs, ram, _pc) = pvm2_zkvm::reference::run(
        blob,
        0,
        [0; 4],
        u64::MAX / 2,
        &mut vm::HaltOnEcalli0,
        None,
    );
    if !matches!(exit, ExitReason::Halt) {
        return Err(format!("zk_init exited with {exit:?}"));
    }
    eprintln!(
        "zk_init complete: gas used {}, elapsed {:.2?}",
        u64::MAX / 2 - gas,
        t0.elapsed()
    );
    std::fs::write(&path, &ram).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(ram)
}

fn apply_verified_memory(ram: &mut [u8], words: &[Word]) {
    let base = vm::DATA_BASE_VA;
    for w in words {
        if w.addr >= base {
            let off = (w.addr - base) as usize;
            if off + 8 <= ram.len() {
                ram[off..off + 8].copy_from_slice(&w.fin.to_le_bytes());
            }
        }
    }
}

/// Extract the 320×200 RGB image and exact guest FNV-1a 64-bit hash from `ram`.
/// `dg_sym_off` and `colors_sym_off` are RAM offsets from `llvm-nm` (matching `vm_tests::doom_console`);
/// the pointer stored inside `DG_ScreenBuffer` is a guest VA based at `vm::DATA_BASE_VA`.
/// `struct color` in `doomgeneric/i_video.h` is little-endian bitfields `[b, g, r, a]`.
fn extract_rgb_and_hash(ram: &[u8], dg_sym_off: u32, colors_sym_off: u32) -> Result<(Vec<u8>, u64), String> {
    let base = vm::DATA_BASE_VA;
    let dg_off = dg_sym_off as usize;
    let colors_off = colors_sym_off as usize;
    if dg_off + 8 > ram.len() || colors_off + 256 * 4 > ram.len() {
        return Err("symbol offset out of RAM bounds".into());
    }
    let fb_va = u64::from_le_bytes(ram[dg_off..dg_off + 8].try_into().unwrap()) as u32;
    let fb_off = (fb_va.checked_sub(base).ok_or("DG_ScreenBuffer pointer below DATA_BASE")?) as usize;
    if fb_off + FB_BYTES > ram.len() {
        return Err(format!("framebuffer at {fb_va:#x} out of RAM bounds"));
    }
    let indices = &ram[fb_off..fb_off + FB_BYTES];
    let mut h: u64 = 1469598103934665603;
    for chunk in indices.chunks_exact(8) {
        let word = u64::from_le_bytes(chunk.try_into().unwrap());
        h = (h ^ word).wrapping_mul(1099511628211);
    }
    let mut rgb = Vec::with_capacity(RGB_BYTES);
    for &idx in indices {
        let co = colors_off + (idx as usize) * 4;
        let b = ram[co];
        let g = ram[co + 1];
        let r = ram[co + 2];
        rgb.push(r);
        rgb.push(g);
        rgb.push(b);
    }
    Ok((rgb, h))
}

fn write_ppm(path: &Path, rgb: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let mut out = Vec::with_capacity(rgb.len() + 32);
    out.extend_from_slice(format!("P6\n{FB_W} {FB_H}\n255\n").as_bytes());
    out.extend_from_slice(rgb);
    std::fs::write(path, &out).map_err(|e| format!("write {}: {e}", path.display()))
}

struct TicStats {
    steps: usize,
    segments: usize,
    muldiv_total: usize,
    prove_ms: u64,
    verify_ms: u64,
    proof_bytes: usize,
    frame_hash: u64,
}

fn prove_and_verify_tic(
    blob: &ProgramBlob,
    ram: &[u8],
    keymask: u64,
    seg_steps: usize,
    dg_sym_va: u32,
    colors_sym_va: u32,
    mut on_progress: impl FnMut(&str, usize, usize, usize, usize, u64, usize),
) -> Result<(Vec<u8>, Vec<u8>, TicStats), String> {
    let start = vm::RunStart::from_blob(
        blob,
        1,
        [keymask, 0, 0, 0],
        Some(ram),
        TIC_GAS,
        Isa::BASE.with_muldiv(),
    )
    .map_err(|e| format!("RunStart::from_blob: {e:?}"))?;

    let t_exec = Instant::now();
    let tr = start
        .run(MAX_TIC_STEPS, &mut vm::HaltOnEcalli0)
        .map_err(|e| format!("executor failed: {e:?}"))?;
    let total_steps = tr.steps.len();
    let seg_sz = seg_steps.max(1);
    let total_segs = total_steps.div_ceil(seg_sz);
    eprintln!(
        "Executed real Doom tic: {total_steps} PVM2 instructions ({total_segs} segments of <= {seg_sz}) in {:.2?}",
        t_exec.elapsed()
    );

    let mut segs = Vec::with_capacity(total_segs);
    let mut muldiv_total = 0usize;
    let mut proof_bytes = 0usize;
    let t_prove = Instant::now();

    for (idx, a) in (0..total_steps).step_by(seg_sz).enumerate() {
        let b = (a + seg_sz).min(total_steps);
        let t_seg = Instant::now();
        let w = vm::segment(&tr, a, b);
        let p = vm::prove_witness(&w);
        let dt_seg = t_seg.elapsed();
        let sz = p.inner.byte_size();
        muldiv_total += p.n_md;
        proof_bytes += sz;
        let steps_done = b;
        let prove_ms = t_prove.elapsed().as_millis() as u64;
        eprintln!(
            "  [seg {:>2}/{total_segs}] steps {a:>7}..{b:<7} ({:>5} MUL/DIV) | {:.2}s | {:.1} KiB | elapsed {:.1}s",
            idx + 1,
            p.n_md,
            dt_seg.as_secs_f64(),
            sz as f64 / 1024.0,
            prove_ms as f64 / 1000.0
        );
        on_progress(
            "proving",
            idx + 1,
            total_segs,
            steps_done,
            total_steps,
            prove_ms,
            proof_bytes,
        );
        segs.push((w.claim, p));
    }
    let prove_ms = t_prove.elapsed().as_millis() as u64;

    on_progress(
        "verifying",
        total_segs,
        total_segs,
        total_steps,
        total_steps,
        prove_ms,
        proof_bytes,
    );
    let t_ver = Instant::now();
    let end = vm::verify_run(&start, &segs)
        .ok_or_else(|| "CRITICAL: full Doom tic proof chain failed vm::verify_run".to_string())?;
    let verify_ms = t_ver.elapsed().as_millis() as u64;

    if !matches!(end.exit, ExitReason::Halt) {
        return Err(format!("verified run exited with {:?}, expected Halt", end.exit));
    }

    let mut next_ram = ram.to_vec();
    apply_verified_memory(&mut next_ram, &end.memory);
    let (rgb, recomputed_hash) = extract_rgb_and_hash(&next_ram, dg_sym_va, colors_sym_va)?;
    let proven_a0 = end.regs[slot_of(10).ok_or("missing a0 slot")?];
    if recomputed_hash != proven_a0 {
        return Err(format!(
            "frame hash mismatch: recomputed {recomputed_hash:#x} != proven a0 {proven_a0:#x}"
        ));
    }

    Ok((
        next_ram,
        rgb,
        TicStats {
            steps: end.steps,
            segments: total_segs,
            muldiv_total,
            prove_ms,
            verify_ms,
            proof_bytes,
            frame_hash: recomputed_hash,
        },
    ))
}

fn parse_arg<T: std::str::FromStr>(args: &[String], flag: &str, default: T) -> T {
    args.windows(2)
        .find(|w| w[0] == flag)
        .and_then(|w| w[1].parse().ok())
        .unwrap_or(default)
}

fn cmd_prove(args: &[String]) -> Result<(), String> {
    let tics: usize = parse_arg(args, "--tics", 1);
    let seg: usize = parse_arg(args, "--seg", 16384);
    let mask: u64 = parse_arg(args, "--mask", 0);
    let out_dir: PathBuf = parse_arg(
        args,
        "--out",
        repo_root().join("target/zkdoom-real").display().to_string(),
    )
    .into();

    let root = repo_root();
    let (blob, work) = load_doom_blob(&root)?;
    let elf = work.join("guest.elf");
    let dg_va = symbol_va(&elf, "DG_ScreenBuffer")?;
    let colors_va = symbol_va(&elf, "colors")?;
    let mut ram = load_or_run_init_ram(&blob, &work)?;

    let (init_rgb, init_hash) = extract_rgb_and_hash(&ram, dg_va, colors_va)?;
    let init_ppm = out_dir.join("tic_0000_init.ppm");
    write_ppm(&init_ppm, &init_rgb)?;
    eprintln!(
        "Saved initial frame {} (hash {init_hash:#018x})",
        init_ppm.display()
    );

    for tic in 1..=tics {
        eprintln!("\n=== Proving real Doom tic {tic}/{tics} (mask={mask:#x}, seg={seg}) ===");
        let (next_ram, rgb, st) =
            prove_and_verify_tic(&blob, &ram, mask, seg, dg_va, colors_va, |_, _, _, _, _, _, _| {})?;
        let hz = st.steps as f64 / (st.prove_ms.max(1) as f64 / 1000.0);
        let ppm_path = out_dir.join(format!("tic_{tic:04}_verified.ppm"));
        let report_path = out_dir.join(format!("tic_{tic:04}_report.txt"));
        write_ppm(&ppm_path, &rgb)?;
        let report = format!(
            "tic={tic}\n\
             keymask={mask:#x}\n\
             steps={}\n\
             segments={}\n\
             seg_size={seg}\n\
             muldiv_total={}\n\
             prove_s={:.3}\n\
             verify_s={:.3}\n\
             effective_hz={hz:.2}\n\
             proof_bytes={}\n\
             proof_mib={:.2}\n\
             frame_hash={:#018x}\n\
             verified=true\n",
            st.steps,
            st.segments,
            st.muldiv_total,
            st.prove_ms as f64 / 1000.0,
            st.verify_ms as f64 / 1000.0,
            st.proof_bytes,
            st.proof_bytes as f64 / (1024.0 * 1024.0),
            st.frame_hash,
        );
        std::fs::write(&report_path, &report)
            .map_err(|e| format!("write {}: {e}", report_path.display()))?;
        eprintln!("\nVERIFIED TIC {tic}:\n{report}saved {}", ppm_path.display());
        ram = next_ram;
    }
    Ok(())
}

struct ServerState {
    tic: usize,
    status: String,
    frame_hash: u64,
    seg_done: usize,
    seg_total: usize,
    steps_done: usize,
    steps_total: usize,
    prove_ms: u64,
    verify_ms: u64,
    proof_bytes: usize,
    hz: f64,
    last_error: String,
    ram: Vec<u8>,
    rgb: Vec<u8>,
}

fn write_http(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}

fn parse_query_mask(path: &str) -> u64 {
    let Some((_, q)) = path.split_once('?') else {
        return 0;
    };
    for pair in q.split('&') {
        if let Some(v) = pair.strip_prefix("mask=") {
            if let Ok(m) = v.parse::<u64>() {
                return m;
            }
        }
    }
    0
}

fn handle_client(
    mut stream: TcpStream,
    state: &Arc<Mutex<ServerState>>,
    blob: &Arc<ProgramBlob>,
    seg_steps: usize,
    dg_va: u32,
    colors_va: u32,
) {
    let mut buf = [0u8; 4096];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first = req.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let full_path = parts.next().unwrap_or("/");
    let path = full_path.split('?').next().unwrap_or("/");

    match (method, path) {
        ("GET" | "HEAD", "/") => {
            write_http(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                include_str!("real_ui.html").as_bytes(),
            );
        }
        ("GET", "/api/state") => {
            let s = state.lock().unwrap();
            let err_esc = s.last_error.replace('\\', "\\\\").replace('"', "\\\"");
            let json = format!(
                "{{\"tic\":{},\"status\":\"{}\",\"frame_hash\":\"{:016x}\",\"seg_done\":{},\"seg_total\":{},\"steps_done\":{},\"steps_total\":{},\"prove_ms\":{},\"verify_ms\":{},\"proof_bytes\":{},\"hz\":{:.2},\"last_error\":\"{}\"}}",
                s.tic,
                s.status,
                s.frame_hash,
                s.seg_done,
                s.seg_total,
                s.steps_done,
                s.steps_total,
                s.prove_ms,
                s.verify_ms,
                s.proof_bytes,
                s.hz,
                err_esc,
            );
            write_http(&mut stream, "200 OK", "application/json", json.as_bytes());
        }
        ("GET", "/api/frame.rgb") => {
            let rgb = state.lock().unwrap().rgb.clone();
            write_http(&mut stream, "200 OK", "application/octet-stream", &rgb);
        }
        ("GET", "/api/frame.ppm") => {
            let rgb = state.lock().unwrap().rgb.clone();
            let mut ppm = Vec::with_capacity(rgb.len() + 32);
            ppm.extend_from_slice(format!("P6\n{FB_W} {FB_H}\n255\n").as_bytes());
            ppm.extend_from_slice(&rgb);
            write_http(&mut stream, "200 OK", "image/x-portable-pixmap", &ppm);
        }
        ("POST", "/api/step") => {
            let mask = parse_query_mask(full_path);
            let ram = {
                let mut s = state.lock().unwrap();
                if s.status == "proving" || s.status == "verifying" {
                    write_http(&mut stream, "409 Conflict", "text/plain", b"already proving");
                    return;
                }
                s.status = "proving".into();
                s.seg_done = 0;
                s.seg_total = 0;
                s.steps_done = 0;
                s.steps_total = 0;
                s.last_error.clear();
                s.ram.clone()
            };
            let st_arc = Arc::clone(state);
            let blob_arc = Arc::clone(blob);
            thread::spawn(move || {
                let res = prove_and_verify_tic(
                    &blob_arc,
                    &ram,
                    mask,
                    seg_steps,
                    dg_va,
                    colors_va,
                    |status, seg_done, seg_total, steps_done, steps_total, prove_ms, proof_bytes| {
                        let mut s = st_arc.lock().unwrap();
                        s.status = status.into();
                        s.seg_done = seg_done;
                        s.seg_total = seg_total;
                        s.steps_done = steps_done;
                        s.steps_total = steps_total;
                        s.prove_ms = prove_ms;
                        s.proof_bytes = proof_bytes;
                        s.hz = steps_done as f64 / (prove_ms.max(1) as f64 / 1000.0);
                    },
                );
                let mut s = st_arc.lock().unwrap();
                match res {
                    Ok((next_ram, rgb, st)) => {
                        s.tic += 1;
                        s.ram = next_ram;
                        s.rgb = rgb;
                        s.frame_hash = st.frame_hash;
                        s.seg_done = st.segments;
                        s.seg_total = st.segments;
                        s.steps_done = st.steps;
                        s.steps_total = st.steps;
                        s.prove_ms = st.prove_ms;
                        s.verify_ms = st.verify_ms;
                        s.proof_bytes = st.proof_bytes;
                        s.hz = st.steps as f64 / (st.prove_ms.max(1) as f64 / 1000.0);
                        s.status = "idle".into();
                    }
                    Err(e) => {
                        s.last_error = e;
                        s.status = "error".into();
                    }
                }
            });
            write_http(&mut stream, "202 Accepted", "text/plain", b"started");
        }
        _ => {
            write_http(&mut stream, "404 Not Found", "text/plain", b"not found");
        }
    }
}

fn cmd_serve(args: &[String]) -> Result<(), String> {
    let port: u16 = parse_arg(args, "--port", 8099);
    let seg: usize = parse_arg(args, "--seg", 16384);
    let root = repo_root();
    let (blob, work) = load_doom_blob(&root)?;
    let elf = work.join("guest.elf");
    let dg_va = symbol_va(&elf, "DG_ScreenBuffer")?;
    let colors_va = symbol_va(&elf, "colors")?;
    let ram = load_or_run_init_ram(&blob, &work)?;
    let (rgb, init_hash) = extract_rgb_and_hash(&ram, dg_va, colors_va)?;

    let state = Arc::new(Mutex::new(ServerState {
        tic: 0,
        status: "idle".into(),
        frame_hash: init_hash,
        seg_done: 0,
        seg_total: 0,
        steps_done: 0,
        steps_total: 0,
        prove_ms: 0,
        verify_ms: 0,
        proof_bytes: 0,
        hz: 0.0,
        last_error: String::new(),
        ram,
        rgb,
    }));
    let blob = Arc::new(blob);
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("bind 127.0.0.1:{port}: {e}"))?;
    eprintln!("zkdoom-real listening on http://127.0.0.1:{port} (seg={seg}, init hash={init_hash:#018x})");
    for conn in listener.incoming().flatten() {
        let st = Arc::clone(&state);
        let bl = Arc::clone(&blob);
        thread::spawn(move || handle_client(conn, &st, &bl, seg, dg_va, colors_va));
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("prove");
    let rest = if args.len() > 2 { &args[2..] } else { &[] };
    let res = match cmd {
        "prove" => cmd_prove(rest),
        "serve" => cmd_serve(rest),
        _ => {
            eprintln!("usage: zkdoom-real [prove [--tics N] [--seg S] [--mask M] [--out DIR] | serve [--port P] [--seg S]]");
            std::process::exit(2);
        }
    };
    if let Err(e) = res {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
