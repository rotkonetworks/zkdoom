//! Minimal, zero-dependency WebAssembly binary encoder (including tail-call opcodes 0x12/0x13).

use alloc::vec::Vec;

pub const VAL_I32: u8 = 0x7F;
pub const VAL_I64: u8 = 0x7E;
pub const FUNCREF: u8 = 0x70;
pub const BLOCK_VOID: u8 = 0x40;

pub fn push_u32_leb(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

pub fn push_i32_leb(out: &mut Vec<u8>, mut v: i32) {
    loop {
        let b = (v & 0x7F) as u8;
        v >>= 7;
        let done = (v == 0 && (b & 0x40) == 0) || (v == -1 && (b & 0x40) != 0);
        out.push(if done { b } else { b | 0x80 });
        if done {
            break;
        }
    }
}

pub fn push_i64_leb(out: &mut Vec<u8>, mut v: i64) {
    loop {
        let b = (v & 0x7F) as u8;
        v >>= 7;
        let done = (v == 0 && (b & 0x40) == 0) || (v == -1 && (b & 0x40) != 0);
        out.push(if done { b } else { b | 0x80 });
        if done {
            break;
        }
    }
}

pub fn push_str(out: &mut Vec<u8>, s: &str) {
    push_u32_leb(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

pub fn push_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    push_u32_leb(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

/// Helper builder for WASM function bodies.
#[derive(Default)]
pub struct Code {
    pub buf: Vec<u8>,
}

impl Code {
    pub fn new() -> Self {
        Self { buf: Vec::with_capacity(256) }
    }

    #[inline] pub fn op(&mut self, b: u8) { self.buf.push(b); }
    #[inline] pub fn unreachable(&mut self) { self.op(0x00); }
    #[inline] pub fn block(&mut self, ty: u8) { self.op(0x02); self.op(ty); }
    #[inline] pub fn loop_(&mut self, ty: u8) { self.op(0x03); self.op(ty); }
    #[inline] pub fn if_(&mut self, ty: u8) { self.op(0x04); self.op(ty); }
    #[inline] pub fn else_(&mut self) { self.op(0x05); }
    #[inline] pub fn end(&mut self) { self.op(0x0B); }
    #[inline] pub fn br(&mut self, depth: u32) { self.op(0x0C); push_u32_leb(&mut self.buf, depth); }
    #[inline] pub fn br_if(&mut self, depth: u32) { self.op(0x0D); push_u32_leb(&mut self.buf, depth); }
    pub fn br_table(&mut self, targets: &[u32], default: u32) {
        self.op(0x0E);
        push_u32_leb(&mut self.buf, targets.len() as u32);
        for &t in targets {
            push_u32_leb(&mut self.buf, t);
        }
        push_u32_leb(&mut self.buf, default);
    }
    #[inline] pub fn ret(&mut self) { self.op(0x0F); }
    #[inline] pub fn call(&mut self, func_idx: u32) { self.op(0x10); push_u32_leb(&mut self.buf, func_idx); }
    #[inline] pub fn call_indirect(&mut self, type_idx: u32, table_idx: u32) {
        self.op(0x11);
        push_u32_leb(&mut self.buf, type_idx);
        push_u32_leb(&mut self.buf, table_idx);
    }
    #[inline] pub fn drop(&mut self) { self.op(0x1A); }
    #[inline] pub fn select(&mut self) { self.op(0x1B); }

    #[inline] pub fn local_get(&mut self, idx: u32) { self.op(0x20); push_u32_leb(&mut self.buf, idx); }
    #[inline] pub fn local_set(&mut self, idx: u32) { self.op(0x21); push_u32_leb(&mut self.buf, idx); }
    #[inline] pub fn local_tee(&mut self, idx: u32) { self.op(0x22); push_u32_leb(&mut self.buf, idx); }
    #[inline] pub fn global_get(&mut self, idx: u32) { self.op(0x23); push_u32_leb(&mut self.buf, idx); }
    #[inline] pub fn global_set(&mut self, idx: u32) { self.op(0x24); push_u32_leb(&mut self.buf, idx); }

    #[inline] fn memop(&mut self, op: u8, align: u32, offset: u32) {
        self.op(op);
        push_u32_leb(&mut self.buf, align);
        push_u32_leb(&mut self.buf, offset);
    }
    #[inline] pub fn i32_load(&mut self, offset: u32) { self.memop(0x28, 0, offset); }
    #[inline] pub fn i64_load(&mut self, offset: u32) { self.memop(0x29, 0, offset); }
    #[inline] pub fn i64_load8_s(&mut self, offset: u32) { self.memop(0x30, 0, offset); }
    #[inline] pub fn i64_load8_u(&mut self, offset: u32) { self.memop(0x31, 0, offset); }
    #[inline] pub fn i64_load16_s(&mut self, offset: u32) { self.memop(0x32, 0, offset); }
    #[inline] pub fn i64_load16_u(&mut self, offset: u32) { self.memop(0x33, 0, offset); }
    #[inline] pub fn i64_load32_s(&mut self, offset: u32) { self.memop(0x34, 0, offset); }
    #[inline] pub fn i64_load32_u(&mut self, offset: u32) { self.memop(0x35, 0, offset); }
    #[inline] pub fn i64_store(&mut self, offset: u32) { self.memop(0x37, 0, offset); }
    #[inline] pub fn i64_store8(&mut self, offset: u32) { self.memop(0x3C, 0, offset); }
    #[inline] pub fn i64_store16(&mut self, offset: u32) { self.memop(0x3D, 0, offset); }
    #[inline] pub fn i64_store32(&mut self, offset: u32) { self.memop(0x3E, 0, offset); }

    #[inline] pub fn i32_const(&mut self, v: i32) { self.op(0x41); push_i32_leb(&mut self.buf, v); }
    #[inline] pub fn i64_const(&mut self, v: i64) { self.op(0x42); push_i64_leb(&mut self.buf, v); }

    // i32 ops
    #[inline] pub fn i32_eqz(&mut self) { self.op(0x45); }
    #[inline] pub fn i32_eq(&mut self) { self.op(0x46); }
    #[inline] pub fn i32_ne(&mut self) { self.op(0x47); }
    #[inline] pub fn i32_lt_s(&mut self) { self.op(0x48); }
    #[inline] pub fn i32_lt_u(&mut self) { self.op(0x49); }
    #[inline] pub fn i32_gt_s(&mut self) { self.op(0x4A); }
    #[inline] pub fn i32_gt_u(&mut self) { self.op(0x4B); }
    #[inline] pub fn i32_ge_u(&mut self) { self.op(0x4F); }

    #[inline] pub fn i32_add(&mut self) { self.op(0x6A); }
    #[inline] pub fn i32_sub(&mut self) { self.op(0x6B); }
    #[inline] pub fn i32_mul(&mut self) { self.op(0x6C); }
    #[inline] pub fn i32_div_s(&mut self) { self.op(0x6D); }
    #[inline] pub fn i32_div_u(&mut self) { self.op(0x6E); }
    #[inline] pub fn i32_rem_s(&mut self) { self.op(0x6F); }
    #[inline] pub fn i32_rem_u(&mut self) { self.op(0x70); }
    #[inline] pub fn i32_and(&mut self) { self.op(0x71); }
    #[inline] pub fn i32_or(&mut self) { self.op(0x72); }
    #[inline] pub fn i32_shl(&mut self) { self.op(0x74); }
    #[inline] pub fn i32_shr_s(&mut self) { self.op(0x75); }
    #[inline] pub fn i32_shr_u(&mut self) { self.op(0x76); }

    // i64 comparisons
    #[inline] pub fn i64_eqz(&mut self) { self.op(0x50); }
    #[inline] pub fn i64_eq(&mut self) { self.op(0x51); }
    #[inline] pub fn i64_ne(&mut self) { self.op(0x52); }
    #[inline] pub fn i64_lt_s(&mut self) { self.op(0x53); }
    #[inline] pub fn i64_lt_u(&mut self) { self.op(0x54); }
    #[inline] pub fn i64_gt_s(&mut self) { self.op(0x55); }
    #[inline] pub fn i64_gt_u(&mut self) { self.op(0x56); }
    #[inline] pub fn i64_le_s(&mut self) { self.op(0x57); }
    #[inline] pub fn i64_le_u(&mut self) { self.op(0x58); }
    #[inline] pub fn i64_ge_s(&mut self) { self.op(0x59); }
    #[inline] pub fn i64_ge_u(&mut self) { self.op(0x5A); }

    // i64 arithmetic
    #[inline] pub fn i64_add(&mut self) { self.op(0x7C); }
    #[inline] pub fn i64_sub(&mut self) { self.op(0x7D); }
    #[inline] pub fn i64_mul(&mut self) { self.op(0x7E); }
    #[inline] pub fn i64_div_s(&mut self) { self.op(0x7F); }
    #[inline] pub fn i64_div_u(&mut self) { self.op(0x80); }
    #[inline] pub fn i64_rem_s(&mut self) { self.op(0x81); }
    #[inline] pub fn i64_rem_u(&mut self) { self.op(0x82); }
    #[inline] pub fn i64_and(&mut self) { self.op(0x83); }
    #[inline] pub fn i64_or(&mut self) { self.op(0x84); }
    #[inline] pub fn i64_xor(&mut self) { self.op(0x85); }
    #[inline] pub fn i64_shl(&mut self) { self.op(0x86); }
    #[inline] pub fn i64_shr_s(&mut self) { self.op(0x87); }
    #[inline] pub fn i64_shr_u(&mut self) { self.op(0x88); }

    // conversions
    #[inline] pub fn i32_wrap_i64(&mut self) { self.op(0xA7); }
    #[inline] pub fn i64_extend_i32_s(&mut self) { self.op(0xAC); }
    #[inline] pub fn i64_extend_i32_u(&mut self) { self.op(0xAD); }

    pub fn finish_body(self, local_decls: &[(u32, u8)]) -> Vec<u8> {
        let mut body = Vec::with_capacity(self.buf.len() + 16);
        push_u32_leb(&mut body, local_decls.len() as u32);
        for &(count, ty) in local_decls {
            push_u32_leb(&mut body, count);
            body.push(ty);
        }
        body.extend_from_slice(&self.buf);
        body.push(0x0B); // function end
        let mut framed = Vec::with_capacity(body.len() + 5);
        push_u32_leb(&mut framed, body.len() as u32);
        framed.extend_from_slice(&body);
        framed
    }
}
