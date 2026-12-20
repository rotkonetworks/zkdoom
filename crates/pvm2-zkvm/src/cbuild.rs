//! Build multi-file freestanding C programs into PVM2 `ProgramBlob`s
//! (clang → RV64 ELF → ld.lld → `nub_linker::link_elf`).

use std::path::{Path, PathBuf};
use std::process::Command;

use nub_program::ProgramBlob;
use rayon::prelude::*;

pub struct CBuild<'a> {
    pub sources: Vec<PathBuf>,
    pub includes: Vec<PathBuf>,
    pub defines: Vec<String>,
    pub march: &'a str,
    pub opt: &'a str,
    /// ELF image base: the nub linker derives the stack size from where read-only data
    /// starts, so this is effectively the stack size.
    pub image_base: u64,
    pub entry: &'a str,
    pub force_include: Option<PathBuf>,
    pub linker_script: Option<PathBuf>,
}

pub fn build(cfg: &CBuild, work: &Path) -> Result<ProgramBlob, String> {
    std::fs::create_dir_all(work).map_err(|e| e.to_string())?;
    let objs: Vec<PathBuf> = cfg
        .sources
        .par_iter()
        .map(|src| -> Result<PathBuf, String> {
            let obj = work.join(format!("{}.o", src.file_stem().unwrap().to_string_lossy()));
            let mut cmd = Command::new("clang");
            cmd.args([
                "--target=riscv64-unknown-none-elf",
                &format!("-march={}", cfg.march),
                "-mabi=lp64e",
                "-fPIE",
                "-fvisibility=hidden",
                "-fdirect-access-external-data",
                cfg.opt,
                "-ffreestanding",
                "-fno-builtin",
                "-fno-stack-protector",
                "-fno-jump-tables",
                "-ffunction-sections",
                "-fdata-sections",
                "-w",
                "-c",
            ]);
            for i in &cfg.includes {
                cmd.arg("-I").arg(i);
            }
            if let Some(h) = &cfg.force_include {
                cmd.arg("-include").arg(h);
            }
            for d in &cfg.defines {
                cmd.arg(format!("-D{d}"));
            }
            let out = cmd.arg(src).arg("-o").arg(&obj).output().map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(format!("{}: {}", src.display(), String::from_utf8_lossy(&out.stderr)));
            }
            Ok(obj)
        })
        .collect::<Result<_, _>>()?;
    let elf = work.join("guest.elf");
    let out = Command::new("ld.lld")
        // page-align every segment: nub-linker misplaces RW data that starts inside the
        // last read-only page (it shifts the RW blob to the next page boundary)
        .args(["--emit-relocs", "--unique", "--gc-sections", "-z", "separate-loadable-segments", "-z", "norelro", "-e", cfg.entry])
        .arg(format!("--image-base={:#x}", cfg.image_base))
        .args(cfg.linker_script.iter().flat_map(|p| ["-T".into(), p.clone().into_os_string()]))
        .args(&objs)
        .arg("-o")
        .arg(&elf)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let bytes = std::fs::read(&elf).map_err(|e| e.to_string())?;
    nub_linker::link_elf(&bytes).map_err(|e| e.to_string())
}

/// doomgeneric (GPL-2, cloned separately) + the PVM2 platform layer and libc shim.
pub fn doom(doomgeneric_dir: &Path, iwad: &Path, work: &Path) -> Result<ProgramBlob, String> {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../guests/doom");
    let mut sources: Vec<PathBuf> = [
        "dummy", "am_map", "doomdef", "doomstat", "dstrings", "d_event", "d_items", "d_iwad",
        "d_loop", "d_main", "d_mode", "d_net", "f_finale", "f_wipe", "g_game", "hu_lib",
        "hu_stuff", "info", "i_cdmus", "i_endoom", "i_joystick", "i_scale", "i_sound",
        "i_system", "i_timer", "memio", "m_argv", "m_bbox", "m_cheat", "m_config", "m_controls",
        "m_fixed", "m_menu", "m_misc", "m_random", "p_ceilng", "p_doors", "p_enemy", "p_floor",
        "p_inter", "p_lights", "p_map", "p_maputl", "p_mobj", "p_plats", "p_pspr", "p_saveg",
        "p_setup", "p_sight", "p_spec", "p_switch", "p_telept", "p_tick", "p_user", "r_bsp",
        "r_data", "r_draw", "r_main", "r_plane", "r_segs", "r_sky", "r_things", "sha1",
        "sounds", "statdump", "st_lib", "st_stuff", "s_sound", "tables", "v_video", "wi_stuff",
        "w_checksum", "w_file", "w_main", "w_wad", "z_zone", "w_file_stdc", "i_input",
        "i_video", "doomgeneric",
    ]
    .iter()
    .map(|f| doomgeneric_dir.join(format!("{f}.c")))
    .collect();
    sources.push(repo.join("doomgeneric_pvm2.c"));
    sources.push(repo.join("libc/pvmlibc.c"));
    build(
        &CBuild {
            sources,
            includes: vec![repo.join("libc/include"), doomgeneric_dir.to_path_buf()],
            defines: vec![
                "CMAP256".into(),
                "DOOMGENERIC_RESX=320".into(),
                "DOOMGENERIC_RESY=200".into(),
                format!("PVM_IWAD_PATH=\"{}\"", iwad.display()),
            ],
            march: "rv64em",
            opt: "-O2",
            image_base: 0x100000,
            entry: "__nub_rt_ep_0_trampoline",
            force_include: Some(repo.join("libc/include/pvm_hidden.h")),
            linker_script: Some(repo.join("pvm2.ld")),
        },
        work,
    )
}
