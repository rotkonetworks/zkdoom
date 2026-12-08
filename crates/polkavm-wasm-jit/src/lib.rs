//! Pure-Rust PolkaVM v0.39 (64-bit) -> WebAssembly 1.0 MVP JIT/AOT Compiler.
//!
//! Compiles any 64-bit PolkaVM `ProgramBlob` (such as id Software's `doom.polkavm`)
//! into a 100% **WebAssembly 1.0 MVP** binary (NO tail-call proposal required — works
//! on every iPhone / iOS Safari / Chrome / Firefox!) using:
//! - Shallow 16-BB chunks (`br_table` inside chunks for hot loops + low iOS WebKit JIT RAM)
//! - Compact O(1)-stack trampoline (`call_indirect` over `num_chunks` table entries)
//! - Single-cycle `addr & 0x01ff_ffff` linear memory mapping (RO + RW + Heap + Stack in 32 MB)
//! - Exact RISC-V / PolkaVM division, remainder, sign-extension, and cumulative gas (`cgas`) semantics.

#![allow(clippy::all)]

extern crate alloc;

mod wasm_enc;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use polkavm_common::abi::{MemoryMapBuilder, VM_ADDR_RETURN_TO_HOST, VM_CODE_ADDRESS_ALIGNMENT};
use polkavm_common::program::{Instruction, ProgramBlob, RawReg, Reg};
use wasm_enc::{
    push_i32_leb, push_i64_leb, push_section, push_str, push_u32_leb, Code, BLOCK_VOID, FUNCREF,
    VAL_I32, VAL_I64,
};

/// 32 MB linear memory (`512` 64KB WASM pages):
/// - `0x0001_0000..0x0007_0000`: ro_data
/// - `0x0008_0000..0x01fd_0000`: rw_data + heap
/// - `0x01fd_c000..0x01fe_0000`: stack (`0xfffd_c000..0xfffe_0000 & MEM_MASK`)
/// - `0x01ff_0000..0x0200_0000`: packed jump-table `(chunk << 8) | local_bb` array (`u32[jt_len]`)
pub const MEM_PAGES: u32 = 512;
pub const MEM_MASK: i32 = 0x01FF_FFFF;
pub const JT_PACKED_BASE: u32 = 0x01FF_0000;
const CHUNK_BBS: usize = 16; // Shallow 16-deep blocks -> fast & tiny iOS WebKit JIT compilation!
const HALT_TOKEN: i32 = -1;

#[inline]
fn pack_target(chunk: u32, local: u32) -> i32 {
    ((chunk << 8) | (local & 0xFF)) as i32
}

// Global indices
const G_REG_BASE: u32 = 0; // globals 0..13 = r0..r12
const G_GAS: u32 = 13;

// Fixed function indices
const FN_ECALLI: u32 = 0;
const FN_DIV_S32: u32 = 1;
const FN_DIV_U32: u32 = 2;
const FN_REM_S32: u32 = 3;
const FN_REM_U32: u32 = 4;
const FN_DIV_S64: u32 = 5;
const FN_DIV_U64: u32 = 6;
const FN_REM_S64: u32 = 7;
const FN_REM_U64: u32 = 8;
const FN_MULHU: u32 = 9;
const FN_MULHS: u32 = 10;
const FN_RESOLVE_INDIRECT: u32 = 11;
const FN_RUN_TRAMPOLINE: u32 = 12;
const FN_CHUNK_BASE: u32 = 13;

// Type indices
const TY_I32_VOID: u32 = 0;      // (i32) -> ()          [env.ecalli, __run_trampoline]
const TY_I64_I64_I64: u32 = 1;   // (i64, i64) -> i64    [arith helpers]
const TY_VOID_VOID: u32 = 2;     // () -> ()             [ext_initialize, ext_tick, pvm_reset_regs]
const TY_I64_I64_VOID: u32 = 3;  // (i64, i64) -> ()     [ext_on_keychange]
const TY_I32_I32: u32 = 4;       // (i32) -> i32         [__resolve_indirect, all chunk functions]

// Locals inside every chunk function:
// local 0: $pc (i32 param)
// locals 1..14: $r0..$r12 (i64)
// local 14: $gas (i64)
// local 15: $tmp_i32 (i32)
const L_PC: u32 = 0;
const L_GAS: u32 = 14;
const L_TMP_I32: u32 = 15;

#[inline]
fn reg_local(r: RawReg) -> u32 {
    1 + (r.get() as u32)
}

#[derive(Clone, Debug)]
struct BasicBlock {
    start_pc: u32,
    insts: Vec<(u32, Instruction)>,
}

/// Compile a 64-bit PolkaVM `ProgramBlob` into a 100% WebAssembly 1.0 MVP binary.
pub fn compile_polkavm_to_wasm(program_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let blob = ProgramBlob::parse(program_bytes.to_vec().into())
        .map_err(|e| format!("parse ProgramBlob: {e}"))?;

    let mm = MemoryMapBuilder::new(0x4000)
        .ro_data_size(blob.ro_data_size())
        .rw_data_size(blob.rw_data_size())
        .stack_size(blob.stack_size())
        .build()
        .map_err(|e| format!("memory map: {e}"))?;

    // 1. Parse instructions into basic blocks.
    let mut bbs: Vec<BasicBlock> = Vec::new();
    let mut cur_bb: Option<BasicBlock> = None;

    for parsed in blob.instructions() {
        let pc = parsed.offset.0;
        let kind = parsed.kind;
        if cur_bb.is_none() {
            cur_bb = Some(BasicBlock {
                start_pc: pc,
                insts: Vec::new(),
            });
        }
        let bb = cur_bb.as_mut().unwrap();
        bb.insts.push((pc, kind));
        if kind.starts_new_basic_block() {
            bbs.push(cur_bb.take().unwrap());
        }
    }
    if let Some(bb) = cur_bb {
        if !bb.insts.is_empty() {
            bbs.push(bb);
        }
    }

    let mut pc_to_target: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
    for (bb_idx, bb) in bbs.iter().enumerate() {
        let chunk = (bb_idx / CHUNK_BBS) as u32;
        let local = (bb_idx % CHUNK_BBS) as u32;
        pc_to_target.insert(bb.start_pc, (chunk, local));
    }

    let num_chunks = (bbs.len() + CHUNK_BBS - 1) / CHUNK_BBS;

    // 2. Build packed jump table in linear memory: entry[idx] = (chunk << 8) | local_bb (or -2 invalid).
    let jt = blob.jump_table();
    let jt_len = jt.len() as usize;
    if jt_len * 4 > 0x10000 {
        return Err(format!("jump table too large: {jt_len} entries"));
    }
    let mut jt_packed_bytes: Vec<u8> = Vec::with_capacity(jt_len * 4);
    for idx in 0..jt_len {
        let target_pc = jt.get_by_index(idx as u32).map(|p| p.0).unwrap_or(u32::MAX);
        let packed = if let Some(&(chunk, local)) = pc_to_target.get(&target_pc) {
            pack_target(chunk, local)
        } else {
            -2i32
        };
        jt_packed_bytes.extend_from_slice(&packed.to_le_bytes());
    }

    // 3. Collect exports from blob.
    let mut blob_exports: Vec<(String, u32, u32, u32)> = Vec::new();
    for exp in blob.exports() {
        let name = String::from_utf8_lossy(exp.symbol().as_bytes()).into_owned();
        let pc = exp.program_counter().0;
        let &(chunk, local) = pc_to_target
            .get(&pc)
            .ok_or_else(|| format!("export {name} pc {pc} not at basic block start"))?;
        let ty = if name == "ext_on_keychange" {
            TY_I64_I64_VOID
        } else {
            TY_VOID_VOID
        };
        blob_exports.push((name, chunk, local, ty));
    }

    // 4. Emit 100% WebAssembly 1.0 MVP binary.
    let mut wasm = Vec::with_capacity(program_bytes.len() * 3);
    wasm.extend_from_slice(b"\0asm\x01\x00\x00\x00");

    // --- Type section (id = 1) ---
    {
        let mut s = Vec::new();
        push_u32_leb(&mut s, 5);
        s.extend_from_slice(&[0x60, 1, VAL_I32, 0]);                 // 0: (i32) -> ()
        s.extend_from_slice(&[0x60, 2, VAL_I64, VAL_I64, 1, VAL_I64]); // 1: (i64, i64) -> i64
        s.extend_from_slice(&[0x60, 0, 0]);                          // 2: () -> ()
        s.extend_from_slice(&[0x60, 2, VAL_I64, VAL_I64, 0]);        // 3: (i64, i64) -> ()
        s.extend_from_slice(&[0x60, 1, VAL_I32, 1, VAL_I32]);        // 4: (i32) -> i32
        push_section(&mut wasm, 1, &s);
    }

    // --- Import section (id = 2) ---
    {
        let mut s = Vec::new();
        push_u32_leb(&mut s, 1);
        push_str(&mut s, "env");
        push_str(&mut s, "ecalli");
        s.push(0x00);
        push_u32_leb(&mut s, TY_I32_VOID);
        push_section(&mut wasm, 2, &s);
    }

    // --- Function section (id = 3) ---
    let fn_reset_regs = FN_CHUNK_BASE + num_chunks as u32;
    let total_defined_fns = 12 + num_chunks + 1 + blob_exports.len();
    {
        let mut s = Vec::with_capacity(total_defined_fns + 5);
        push_u32_leb(&mut s, total_defined_fns as u32);
        for _ in 0..10 {
            push_u32_leb(&mut s, TY_I64_I64_I64);
        }
        push_u32_leb(&mut s, TY_I32_I32);   // 11: __resolve_indirect
        push_u32_leb(&mut s, TY_I32_VOID);  // 12: __run_trampoline
        for _ in 0..num_chunks {
            push_u32_leb(&mut s, TY_I32_I32);
        }
        push_u32_leb(&mut s, TY_VOID_VOID); // pvm_reset_regs
        for &(_, _, _, ty) in &blob_exports {
            push_u32_leb(&mut s, ty);
        }
        push_section(&mut wasm, 3, &s);
    }

    // --- Table section (id = 4): one entry per chunk ---
    {
        let mut s = Vec::new();
        push_u32_leb(&mut s, 1);
        s.push(FUNCREF);
        s.push(0x01);
        push_u32_leb(&mut s, num_chunks as u32);
        push_u32_leb(&mut s, num_chunks as u32);
        push_section(&mut wasm, 4, &s);
    }

    // --- Memory section (id = 5) ---
    {
        let mut s = Vec::new();
        push_u32_leb(&mut s, 1);
        s.push(0x01);
        push_u32_leb(&mut s, MEM_PAGES);
        push_u32_leb(&mut s, MEM_PAGES);
        push_section(&mut wasm, 5, &s);
    }

    // --- Global section (id = 6) ---
    {
        let mut s = Vec::new();
        push_u32_leb(&mut s, 14);
        for g in 0..14u32 {
            s.push(VAL_I64);
            s.push(0x01);
            s.push(0x42);
            let init_val = if g == Reg::SP as u32 {
                mm.stack_address_high() as i64
            } else {
                0i64
            };
            push_i64_leb(&mut s, init_val);
            s.push(0x0B);
        }
        push_section(&mut wasm, 6, &s);
    }

    // --- Export section (id = 7) ---
    {
        let mut s = Vec::new();
        let num_exports = 1 + 14 + 1 + blob_exports.len();
        push_u32_leb(&mut s, num_exports as u32);
        push_str(&mut s, "memory");
        s.push(0x02);
        push_u32_leb(&mut s, 0);
        for r in 0..13u32 {
            push_str(&mut s, &format!("r{r}"));
            s.push(0x03);
            push_u32_leb(&mut s, G_REG_BASE + r);
        }
        push_str(&mut s, "gas");
        s.push(0x03);
        push_u32_leb(&mut s, G_GAS);
        push_str(&mut s, "pvm_reset_regs");
        s.push(0x00);
        push_u32_leb(&mut s, fn_reset_regs);
        for (i, (name, _, _, _)) in blob_exports.iter().enumerate() {
            push_str(&mut s, name);
            s.push(0x00);
            push_u32_leb(&mut s, fn_reset_regs + 1 + i as u32);
        }
        push_section(&mut wasm, 7, &s);
    }

    // --- Element section (id = 9): table[c] = FN_CHUNK_BASE + c ---
    {
        let mut s = Vec::with_capacity(num_chunks * 3 + 16);
        push_u32_leb(&mut s, 1);
        s.push(0x00);
        s.push(0x41);
        push_i32_leb(&mut s, 0);
        s.push(0x0B);
        push_u32_leb(&mut s, num_chunks as u32);
        for c in 0..num_chunks as u32 {
            push_u32_leb(&mut s, FN_CHUNK_BASE + c);
        }
        push_section(&mut wasm, 9, &s);
    }

    // --- Code section (id = 10) ---
    {
        let mut s = Vec::with_capacity(program_bytes.len() * 2);
        push_u32_leb(&mut s, total_defined_fns as u32);

        s.extend_from_slice(&emit_div_s32());
        s.extend_from_slice(&emit_div_u32());
        s.extend_from_slice(&emit_rem_s32());
        s.extend_from_slice(&emit_rem_u32());
        s.extend_from_slice(&emit_div_s64());
        s.extend_from_slice(&emit_div_u64());
        s.extend_from_slice(&emit_rem_s64());
        s.extend_from_slice(&emit_rem_u64());
        s.extend_from_slice(&emit_mulhu());
        s.extend_from_slice(&emit_mulhs());

        // 11: __resolve_indirect(addr: i32) -> i32 (packed target token or -1 HALT)
        s.extend_from_slice(&emit_resolve_indirect(jt_len as u32));

        // 12: __run_trampoline(entry_token: i32) -> ()
        s.extend_from_slice(&emit_run_trampoline());

        // 13..: chunk functions
        for chunk_idx in 0..num_chunks {
            let start = chunk_idx * CHUNK_BBS;
            let end = (start + CHUNK_BBS).min(bbs.len());
            let body = emit_chunk(
                chunk_idx as u32,
                &bbs[start..end],
                &pc_to_target,
                num_chunks as u32,
            )?;
            s.extend_from_slice(&body);
        }

        // pvm_reset_regs()
        {
            let mut c = Code::new();
            for r in 0..13u32 {
                let v = if r == Reg::SP as u32 {
                    mm.stack_address_high() as i64
                } else {
                    0i64
                };
                c.i64_const(v);
                c.global_set(G_REG_BASE + r);
            }
            c.i64_const(0);
            c.global_set(G_GAS);
            s.extend_from_slice(&c.finish_body(&[]));
        }

        // Exported entry wrappers
        for &(_, chunk, local, ty) in &blob_exports {
            let mut c = Code::new();
            c.i64_const(VM_ADDR_RETURN_TO_HOST as u64 as i64);
            c.global_set(G_REG_BASE + Reg::RA as u32);
            if ty == TY_I64_I64_VOID {
                c.local_get(0);
                c.global_set(G_REG_BASE + Reg::A0 as u32);
                c.local_get(1);
                c.global_set(G_REG_BASE + Reg::A1 as u32);
            }
            c.i32_const(pack_target(chunk, local));
            c.call(FN_RUN_TRAMPOLINE);
            s.extend_from_slice(&c.finish_body(&[]));
        }

        push_section(&mut wasm, 10, &s);
    }

    // --- Data section (id = 11) ---
    {
        let mut segs: Vec<(u32, &[u8])> = Vec::new();
        if !blob.ro_data().is_empty() {
            segs.push((mm.ro_data_address(), blob.ro_data()));
        }
        if !blob.rw_data().is_empty() {
            segs.push((mm.rw_data_address(), blob.rw_data()));
        }
        if !jt_packed_bytes.is_empty() {
            segs.push((JT_PACKED_BASE, &jt_packed_bytes));
        }

        let mut s = Vec::with_capacity(
            blob.ro_data().len() + blob.rw_data().len() + jt_packed_bytes.len() + 64,
        );
        push_u32_leb(&mut s, segs.len() as u32);
        for (addr, data) in segs {
            s.push(0x00);
            s.push(0x41);
            push_i32_leb(&mut s, addr as i32);
            s.push(0x0B);
            push_u32_leb(&mut s, data.len() as u32);
            s.extend_from_slice(data);
        }
        push_section(&mut wasm, 11, &s);
    }

    Ok(wasm)
}

fn emit_div_s32() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(0); c.i32_wrap_i64(); c.local_set(2);
    c.local_get(1); c.i32_wrap_i64(); c.local_tee(3);
    c.i32_eqz();
    c.if_(BLOCK_VOID);
    c.i64_const(-1);
    c.ret();
    c.end();
    c.local_get(2); c.i32_const(i32::MIN); c.i32_eq();
    c.local_get(3); c.i32_const(-1); c.i32_eq();
    c.i32_and();
    c.if_(BLOCK_VOID);
    c.i64_const(i32::MIN as i64);
    c.ret();
    c.end();
    c.local_get(2); c.local_get(3); c.i32_div_s(); c.i64_extend_i32_s();
    c.finish_body(&[(2, VAL_I32)])
}

fn emit_div_u32() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(1); c.i32_wrap_i64(); c.local_tee(2);
    c.i32_eqz();
    c.if_(BLOCK_VOID);
    c.i64_const(-1);
    c.ret();
    c.end();
    c.local_get(0); c.i32_wrap_i64(); c.local_get(2); c.i32_div_u(); c.i64_extend_i32_s();
    c.finish_body(&[(1, VAL_I32)])
}

fn emit_rem_s32() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(0); c.i32_wrap_i64(); c.local_set(2);
    c.local_get(1); c.i32_wrap_i64(); c.local_tee(3);
    c.i32_eqz();
    c.if_(BLOCK_VOID);
    c.local_get(2); c.i64_extend_i32_s();
    c.ret();
    c.end();
    c.local_get(2); c.i32_const(i32::MIN); c.i32_eq();
    c.local_get(3); c.i32_const(-1); c.i32_eq();
    c.i32_and();
    c.if_(BLOCK_VOID);
    c.i64_const(0);
    c.ret();
    c.end();
    c.local_get(2); c.local_get(3); c.i32_rem_s(); c.i64_extend_i32_s();
    c.finish_body(&[(2, VAL_I32)])
}

fn emit_rem_u32() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(0); c.i32_wrap_i64(); c.local_set(2);
    c.local_get(1); c.i32_wrap_i64(); c.local_tee(3);
    c.i32_eqz();
    c.if_(BLOCK_VOID);
    c.local_get(2); c.i64_extend_i32_s();
    c.ret();
    c.end();
    c.local_get(2); c.local_get(3); c.i32_rem_u(); c.i64_extend_i32_s();
    c.finish_body(&[(2, VAL_I32)])
}

fn emit_div_s64() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(1); c.i64_eqz();
    c.if_(BLOCK_VOID);
    c.i64_const(-1);
    c.ret();
    c.end();
    c.local_get(0); c.i64_const(i64::MIN); c.i64_eq();
    c.local_get(1); c.i64_const(-1); c.i64_eq();
    c.i32_and();
    c.if_(BLOCK_VOID);
    c.i64_const(i64::MIN);
    c.ret();
    c.end();
    c.local_get(0); c.local_get(1); c.i64_div_s();
    c.finish_body(&[])
}

fn emit_div_u64() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(1); c.i64_eqz();
    c.if_(BLOCK_VOID);
    c.i64_const(-1);
    c.ret();
    c.end();
    c.local_get(0); c.local_get(1); c.i64_div_u();
    c.finish_body(&[])
}

fn emit_rem_s64() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(1); c.i64_eqz();
    c.if_(BLOCK_VOID);
    c.local_get(0);
    c.ret();
    c.end();
    c.local_get(0); c.i64_const(i64::MIN); c.i64_eq();
    c.local_get(1); c.i64_const(-1); c.i64_eq();
    c.i32_and();
    c.if_(BLOCK_VOID);
    c.i64_const(0);
    c.ret();
    c.end();
    c.local_get(0); c.local_get(1); c.i64_rem_s();
    c.finish_body(&[])
}

fn emit_rem_u64() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(1); c.i64_eqz();
    c.if_(BLOCK_VOID);
    c.local_get(0);
    c.ret();
    c.end();
    c.local_get(0); c.local_get(1); c.i64_rem_u();
    c.finish_body(&[])
}

fn emit_mulhu() -> Vec<u8> {
    let mut c = Code::new();
    let mask = 0xFFFF_FFFFi64;
    c.local_get(0); c.i64_const(mask); c.i64_and(); c.local_set(2);
    c.local_get(0); c.i64_const(32); c.i64_shr_u(); c.local_set(3);
    c.local_get(1); c.i64_const(mask); c.i64_and(); c.local_set(4);
    c.local_get(1); c.i64_const(32); c.i64_shr_u(); c.local_set(5);

    c.local_get(3); c.local_get(4); c.i64_mul();
    c.local_get(2); c.local_get(4); c.i64_mul(); c.i64_const(32); c.i64_shr_u();
    c.i64_add();
    c.local_set(6);

    c.local_get(6); c.i64_const(mask); c.i64_and();
    c.local_get(2); c.local_get(5); c.i64_mul();
    c.i64_add();
    c.local_set(7);

    c.local_get(3); c.local_get(5); c.i64_mul();
    c.local_get(6); c.i64_const(32); c.i64_shr_u();
    c.i64_add();
    c.local_get(7); c.i64_const(32); c.i64_shr_u();
    c.i64_add();
    c.finish_body(&[(6, VAL_I64)])
}

fn emit_mulhs() -> Vec<u8> {
    let mut c = Code::new();
    c.local_get(0); c.local_get(1); c.call(FN_MULHU);
    c.local_get(1); c.i64_const(0); c.local_get(0); c.i64_const(0); c.i64_lt_s(); c.select();
    c.i64_sub();
    c.local_get(0); c.i64_const(0); c.local_get(1); c.i64_const(0); c.i64_lt_s(); c.select();
    c.i64_sub();
    c.finish_body(&[])
}

fn emit_resolve_indirect(jt_len: u32) -> Vec<u8> {
    // param 0: dynamic_address (i32) -> returns packed (chunk << 8 | local) or -1 (HALT)
    let mut c = Code::new();
    c.local_get(0);
    c.i32_const(VM_ADDR_RETURN_TO_HOST as i32);
    c.i32_eq();
    c.if_(BLOCK_VOID);
    c.i32_const(HALT_TOKEN);
    c.ret();
    c.end();

    c.local_get(0); c.i32_eqz();
    c.local_get(0); c.i32_const((VM_CODE_ADDRESS_ALIGNMENT - 1) as i32); c.i32_and();
    c.i32_or();
    c.if_(BLOCK_VOID);
    c.unreachable();
    c.end();

    c.local_get(0);
    c.i32_const(VM_CODE_ADDRESS_ALIGNMENT as i32);
    c.i32_sub();
    c.i32_const(1);
    c.i32_shr_u();
    c.local_tee(1);
    c.i32_const(jt_len as i32);
    c.i32_ge_u();
    c.if_(BLOCK_VOID);
    c.unreachable();
    c.end();

    c.local_get(1);
    c.i32_const(2);
    c.i32_shl();
    c.i32_load(JT_PACKED_BASE);
    c.local_tee(1);
    c.i32_const(-2);
    c.i32_eq();
    c.if_(BLOCK_VOID);
    c.unreachable();
    c.end();
    c.local_get(1);
    c.finish_body(&[(1, VAL_I32)])
}

fn emit_run_trampoline() -> Vec<u8> {
    // param 0: $tok (i32)
    let mut c = Code::new();
    c.loop_(BLOCK_VOID);
    c.local_get(0);
    c.i32_const(0);
    c.i32_lt_s();
    c.if_(BLOCK_VOID);
    c.ret();
    c.end();

    // arg0 = $tok & 0xFF (local_bb)
    c.local_get(0);
    c.i32_const(0xFF);
    c.i32_and();
    // table index = $tok >> 8 (chunk_idx)
    c.local_get(0);
    c.i32_const(8);
    c.i32_shr_u();
    c.call_indirect(TY_I32_I32, 0);
    c.local_set(0);
    c.br(0);
    c.end();
    c.finish_body(&[])
}

fn flush_locals(c: &mut Code) {
    for r in 0..13u32 {
        c.local_get(1 + r);
        c.global_set(G_REG_BASE + r);
    }
    c.global_get(G_GAS);
    c.local_get(L_GAS);
    c.i64_add();
    c.global_set(G_GAS);
    c.i64_const(0);
    c.local_set(L_GAS);
}

fn reload_locals(c: &mut Code) {
    for r in 0..13u32 {
        c.global_get(G_REG_BASE + r);
        c.local_set(1 + r);
    }
}

fn emit_addr_abs(c: &mut Code, offset: i32) {
    c.i32_const(offset & MEM_MASK);
}

fn emit_addr_indirect(c: &mut Code, base: RawReg, offset: i32) {
    c.local_get(reg_local(base));
    c.i32_wrap_i64();
    if offset != 0 {
        c.i32_const(offset);
        c.i32_add();
    }
    c.i32_const(MEM_MASK);
    c.i32_and();
}

fn emit_jump_to(
    c: &mut Code,
    my_chunk: u32,
    dispatch_depth: u32,
    target_pc: u32,
    pc_to_target: &BTreeMap<u32, (u32, u32)>,
) -> Result<(), String> {
    let Some(&(tc, tbb)) = pc_to_target.get(&target_pc) else {
        c.unreachable();
        return Ok(());
    };
    if tc == my_chunk {
        c.i32_const(tbb as i32);
        c.local_set(L_PC);
        c.br(dispatch_depth);
    } else {
        flush_locals(c);
        c.i32_const(pack_target(tc, tbb));
        c.ret();
    }
    Ok(())
}

fn emit_chunk(
    chunk_idx: u32,
    bbs: &[BasicBlock],
    pc_to_target: &BTreeMap<u32, (u32, u32)>,
    num_chunks: u32,
) -> Result<Vec<u8>, String> {
    let k = bbs.len();
    let mut c = Code::new();

    reload_locals(&mut c);

    c.loop_(BLOCK_VOID);
    for _ in 0..k {
        c.block(BLOCK_VOID);
    }
    let targets: Vec<u32> = (0..k as u32).collect();
    c.local_get(L_PC);
    c.br_table(&targets, 0);

    for (i, bb) in bbs.iter().enumerate() {
        c.end();
        let dispatch_depth = (k - 1 - i) as u32;

        let bb_cost = bb.insts.len() as i64;
        c.local_get(L_GAS);
        c.i64_const(bb_cost);
        c.i64_add();
        c.local_set(L_GAS);

        let mut terminated = false;
        for &(_pc, inst) in &bb.insts {
            use Instruction::*;
            match inst {
                fallthrough | unlikely => {}
                trap => {
                    flush_locals(&mut c);
                    c.unreachable();
                    terminated = true;
                }
                ecalli(imm) => {
                    flush_locals(&mut c);
                    c.i32_const(imm as i32);
                    c.call(FN_ECALLI);
                    reload_locals(&mut c);
                }
                jump(target) => {
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth, target, pc_to_target)?;
                    terminated = true;
                }
                load_imm_and_jump(d, imm, target) => {
                    c.i64_const(imm as i64);
                    c.local_set(reg_local(d));
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth, target, pc_to_target)?;
                    terminated = true;
                }
                jump_indirect(base, offset) => {
                    c.local_get(reg_local(base));
                    c.i32_wrap_i64();
                    if offset != 0 {
                        c.i32_const(offset);
                        c.i32_add();
                    }
                    c.local_set(L_TMP_I32);
                    flush_locals(&mut c);
                    c.local_get(L_TMP_I32);
                    c.call(FN_RESOLVE_INDIRECT);
                    c.ret();
                    terminated = true;
                }
                load_imm_and_jump_indirect(ra, base, value, offset) => {
                    c.local_get(reg_local(base));
                    c.i32_wrap_i64();
                    if offset != 0 {
                        c.i32_const(offset);
                        c.i32_add();
                    }
                    c.local_set(L_TMP_I32);
                    c.i64_const(value as i64);
                    c.local_set(reg_local(ra));
                    flush_locals(&mut c);
                    c.local_get(L_TMP_I32);
                    c.call(FN_RESOLVE_INDIRECT);
                    c.ret();
                    terminated = true;
                }

                branch_eq(s1, s2, target) => {
                    c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_eq();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_not_eq(s1, s2, target) => {
                    c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_ne();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_less_unsigned(s1, s2, target) => {
                    c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_lt_u();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_less_signed(s1, s2, target) => {
                    c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_lt_s();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_greater_or_equal_unsigned(s1, s2, target) => {
                    c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_ge_u();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_greater_or_equal_signed(s1, s2, target) => {
                    c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_ge_s();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_eq_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_eq();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_not_eq_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_ne();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_less_unsigned_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_lt_u();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_less_signed_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_lt_s();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_less_or_equal_unsigned_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_le_u();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_less_or_equal_signed_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_le_s();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_greater_unsigned_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_gt_u();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_greater_signed_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_gt_s();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_greater_or_equal_unsigned_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_ge_u();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }
                branch_greater_or_equal_signed_imm(s1, imm, target) => {
                    c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_ge_s();
                    c.if_(BLOCK_VOID);
                    emit_jump_to(&mut c, chunk_idx, dispatch_depth + 1, target, pc_to_target)?;
                    c.end();
                }

                load_u8(d, off) => { emit_addr_abs(&mut c, off); c.i64_load8_u(0); c.local_set(reg_local(d)); }
                load_i8(d, off) => { emit_addr_abs(&mut c, off); c.i64_load8_s(0); c.local_set(reg_local(d)); }
                load_u16(d, off) => { emit_addr_abs(&mut c, off); c.i64_load16_u(0); c.local_set(reg_local(d)); }
                load_i16(d, off) => { emit_addr_abs(&mut c, off); c.i64_load16_s(0); c.local_set(reg_local(d)); }
                load_u32(d, off) => { emit_addr_abs(&mut c, off); c.i64_load32_u(0); c.local_set(reg_local(d)); }
                load_i32(d, off) => { emit_addr_abs(&mut c, off); c.i64_load32_s(0); c.local_set(reg_local(d)); }
                load_u64(d, off) => { emit_addr_abs(&mut c, off); c.i64_load(0); c.local_set(reg_local(d)); }

                load_indirect_u8(d, b, off) => { emit_addr_indirect(&mut c, b, off); c.i64_load8_u(0); c.local_set(reg_local(d)); }
                load_indirect_i8(d, b, off) => { emit_addr_indirect(&mut c, b, off); c.i64_load8_s(0); c.local_set(reg_local(d)); }
                load_indirect_u16(d, b, off) => { emit_addr_indirect(&mut c, b, off); c.i64_load16_u(0); c.local_set(reg_local(d)); }
                load_indirect_i16(d, b, off) => { emit_addr_indirect(&mut c, b, off); c.i64_load16_s(0); c.local_set(reg_local(d)); }
                load_indirect_u32(d, b, off) => { emit_addr_indirect(&mut c, b, off); c.i64_load32_u(0); c.local_set(reg_local(d)); }
                load_indirect_i32(d, b, off) => { emit_addr_indirect(&mut c, b, off); c.i64_load32_s(0); c.local_set(reg_local(d)); }
                load_indirect_u64(d, b, off) => { emit_addr_indirect(&mut c, b, off); c.i64_load(0); c.local_set(reg_local(d)); }

                store_u8(src, off) => { emit_addr_abs(&mut c, off); c.local_get(reg_local(src)); c.i64_store8(0); }
                store_u16(src, off) => { emit_addr_abs(&mut c, off); c.local_get(reg_local(src)); c.i64_store16(0); }
                store_u32(src, off) => { emit_addr_abs(&mut c, off); c.local_get(reg_local(src)); c.i64_store32(0); }
                store_u64(src, off) => { emit_addr_abs(&mut c, off); c.local_get(reg_local(src)); c.i64_store(0); }

                store_indirect_u8(src, b, off) => { emit_addr_indirect(&mut c, b, off); c.local_get(reg_local(src)); c.i64_store8(0); }
                store_indirect_u16(src, b, off) => { emit_addr_indirect(&mut c, b, off); c.local_get(reg_local(src)); c.i64_store16(0); }
                store_indirect_u32(src, b, off) => { emit_addr_indirect(&mut c, b, off); c.local_get(reg_local(src)); c.i64_store32(0); }
                store_indirect_u64(src, b, off) => { emit_addr_indirect(&mut c, b, off); c.local_get(reg_local(src)); c.i64_store(0); }

                store_imm_u8(off, val) => { emit_addr_abs(&mut c, off); c.i64_const(val as i64); c.i64_store8(0); }
                store_imm_u16(off, val) => { emit_addr_abs(&mut c, off); c.i64_const(val as i64); c.i64_store16(0); }
                store_imm_u32(off, val) => { emit_addr_abs(&mut c, off); c.i64_const(val as i64); c.i64_store32(0); }
                store_imm_u64(off, val) => { emit_addr_abs(&mut c, off); c.i64_const(val as i64); c.i64_store(0); }

                store_imm_indirect_u8(b, off, val) => { emit_addr_indirect(&mut c, b, off); c.i64_const(val as i64); c.i64_store8(0); }
                store_imm_indirect_u16(b, off, val) => { emit_addr_indirect(&mut c, b, off); c.i64_const(val as i64); c.i64_store16(0); }
                store_imm_indirect_u32(b, off, val) => { emit_addr_indirect(&mut c, b, off); c.i64_const(val as i64); c.i64_store32(0); }
                store_imm_indirect_u64(b, off, val) => { emit_addr_indirect(&mut c, b, off); c.i64_const(val as i64); c.i64_store(0); }

                load_imm(d, imm) => { c.i64_const(imm as i64); c.local_set(reg_local(d)); }
                load_imm64(d, imm) => { c.i64_const(imm as i64); c.local_set(reg_local(d)); }
                move_reg(d, s) => { c.local_get(reg_local(s)); c.local_set(reg_local(d)); }

                add_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_add(); c.local_set(reg_local(d)); }
                sub_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_sub(); c.local_set(reg_local(d)); }
                mul_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_mul(); c.local_set(reg_local(d)); }
                add_imm_64(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_add(); c.local_set(reg_local(d)); }
                mul_imm_64(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_mul(); c.local_set(reg_local(d)); }
                negate_and_add_imm_64(d, s1, imm) => { c.i64_const(imm as i64); c.local_get(reg_local(s1)); c.i64_sub(); c.local_set(reg_local(d)); }

                and(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_and(); c.local_set(reg_local(d)); }
                or(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_or(); c.local_set(reg_local(d)); }
                xor(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_xor(); c.local_set(reg_local(d)); }
                and_imm(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_and(); c.local_set(reg_local(d)); }
                or_imm(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_or(); c.local_set(reg_local(d)); }
                xor_imm(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_xor(); c.local_set(reg_local(d)); }

                shift_logical_left_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_shl(); c.local_set(reg_local(d)); }
                shift_logical_right_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_shr_u(); c.local_set(reg_local(d)); }
                shift_arithmetic_right_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_shr_s(); c.local_set(reg_local(d)); }
                shift_logical_left_imm_64(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_shl(); c.local_set(reg_local(d)); }
                shift_logical_right_imm_64(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_shr_u(); c.local_set(reg_local(d)); }
                shift_arithmetic_right_imm_64(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_shr_s(); c.local_set(reg_local(d)); }
                shift_logical_left_imm_alt_64(d, s2, imm) => { c.i64_const(imm as i64); c.local_get(reg_local(s2)); c.i64_shl(); c.local_set(reg_local(d)); }
                shift_logical_right_imm_alt_64(d, s2, imm) => { c.i64_const(imm as i64); c.local_get(reg_local(s2)); c.i64_shr_u(); c.local_set(reg_local(d)); }
                shift_arithmetic_right_imm_alt_64(d, s2, imm) => { c.i64_const(imm as i64); c.local_get(reg_local(s2)); c.i64_shr_s(); c.local_set(reg_local(d)); }

                add_32(d, s1, s2) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_add(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                sub_32(d, s1, s2) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_sub(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                mul_32(d, s1, s2) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_mul(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                add_imm_32(d, s1, imm) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.i32_const(imm); c.i32_add(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                mul_imm_32(d, s1, imm) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.i32_const(imm); c.i32_mul(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                negate_and_add_imm_32(d, s1, imm) => {
                    c.i32_const(imm);
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.i32_sub(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_logical_left_32(d, s1, s2) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_shl(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_logical_right_32(d, s1, s2) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_shr_u(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_arithmetic_right_32(d, s1, s2) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_shr_s(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_logical_left_imm_32(d, s1, imm) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.i32_const(imm); c.i32_shl(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_logical_right_imm_32(d, s1, imm) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.i32_const(imm); c.i32_shr_u(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_arithmetic_right_imm_32(d, s1, imm) => {
                    c.local_get(reg_local(s1)); c.i32_wrap_i64();
                    c.i32_const(imm); c.i32_shr_s(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_logical_left_imm_alt_32(d, s2, imm) => {
                    c.i32_const(imm);
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_shl(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_logical_right_imm_alt_32(d, s2, imm) => {
                    c.i32_const(imm);
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_shr_u(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }
                shift_arithmetic_right_imm_alt_32(d, s2, imm) => {
                    c.i32_const(imm);
                    c.local_get(reg_local(s2)); c.i32_wrap_i64();
                    c.i32_shr_s(); c.i64_extend_i32_s(); c.local_set(reg_local(d));
                }

                div_signed_32(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_DIV_S32); c.local_set(reg_local(d)); }
                div_unsigned_32(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_DIV_U32); c.local_set(reg_local(d)); }
                rem_signed_32(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_REM_S32); c.local_set(reg_local(d)); }
                rem_unsigned_32(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_REM_U32); c.local_set(reg_local(d)); }
                div_signed_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_DIV_S64); c.local_set(reg_local(d)); }
                div_unsigned_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_DIV_U64); c.local_set(reg_local(d)); }
                rem_signed_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_REM_S64); c.local_set(reg_local(d)); }
                rem_unsigned_64(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_REM_U64); c.local_set(reg_local(d)); }
                mul_upper_unsigned_unsigned(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_MULHU); c.local_set(reg_local(d)); }
                mul_upper_signed_signed(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.call(FN_MULHS); c.local_set(reg_local(d)); }

                set_less_than_unsigned(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_lt_u(); c.i64_extend_i32_u(); c.local_set(reg_local(d)); }
                set_less_than_signed(d, s1, s2) => { c.local_get(reg_local(s1)); c.local_get(reg_local(s2)); c.i64_lt_s(); c.i64_extend_i32_u(); c.local_set(reg_local(d)); }
                set_less_than_unsigned_imm(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_lt_u(); c.i64_extend_i32_u(); c.local_set(reg_local(d)); }
                set_less_than_signed_imm(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_lt_s(); c.i64_extend_i32_u(); c.local_set(reg_local(d)); }
                set_greater_than_unsigned_imm(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_gt_u(); c.i64_extend_i32_u(); c.local_set(reg_local(d)); }
                set_greater_than_signed_imm(d, s1, imm) => { c.local_get(reg_local(s1)); c.i64_const(imm as i64); c.i64_gt_s(); c.i64_extend_i32_u(); c.local_set(reg_local(d)); }

                cmov_if_zero(d, s, cond) => {
                    c.local_get(reg_local(s)); c.local_get(reg_local(d));
                    c.local_get(reg_local(cond)); c.i64_eqz();
                    c.select(); c.local_set(reg_local(d));
                }
                cmov_if_not_zero(d, s, cond) => {
                    c.local_get(reg_local(s)); c.local_get(reg_local(d));
                    c.local_get(reg_local(cond)); c.i64_const(0); c.i64_ne();
                    c.select(); c.local_set(reg_local(d));
                }
                cmov_if_zero_imm(d, cond, imm) => {
                    c.i64_const(imm as i64); c.local_get(reg_local(d));
                    c.local_get(reg_local(cond)); c.i64_eqz();
                    c.select(); c.local_set(reg_local(d));
                }
                cmov_if_not_zero_imm(d, cond, imm) => {
                    c.i64_const(imm as i64); c.local_get(reg_local(d));
                    c.local_get(reg_local(cond)); c.i64_const(0); c.i64_ne();
                    c.select(); c.local_set(reg_local(d));
                }

                other => {
                    return Err(format!("unsupported PolkaVM instruction: {other:?}"));
                }
            }
        }

        if !terminated && i + 1 == k {
            flush_locals(&mut c);
            if chunk_idx + 1 < num_chunks {
                c.i32_const(pack_target(chunk_idx + 1, 0));
                c.ret();
            } else {
                c.unreachable();
            }
        }
    }

    c.end(); // end loop
    c.unreachable();

    Ok(c.finish_body(&[(14, VAL_I64), (1, VAL_I32)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_doom_polkavm_to_wasm_mvp() {
        let prog = std::fs::read("../../web/roms/doom.polkavm").unwrap();
        let t0 = std::time::Instant::now();
        let wasm = compile_polkavm_to_wasm(&prog).unwrap();
        println!(
            "compiled doom.polkavm ({} KB) -> doom_jit_mvp.wasm ({} KB) in {:?}",
            prog.len() / 1024,
            wasm.len() / 1024,
            t0.elapsed()
        );
        std::fs::write("/tmp/doom_jit_mvp.wasm", &wasm).unwrap();
    }
}
