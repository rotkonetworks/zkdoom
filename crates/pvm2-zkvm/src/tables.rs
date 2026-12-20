//! ROM (instruction table) and RAM (word table). Both are public except for the column
//! of final-access timestamps, which closes the offline memory-checking multisets.

use crate::cpu::{TAG_FETCH, TAG_MEM, TAG_PAGE};
use crate::engine::{Acc, Air, Bus, Row, Side};
use crate::field::Fe;
use crate::micro::{Micro, NM};

pub struct RomAir {
    pub log_rows: usize,
    pub micro: Vec<Micro>,
}

impl RomAir {
    pub fn init_product(&self, bus: &Bus) -> Fe {
        let mut p = Fe::ONE;
        for m in &self.micro {
            let mut t = Vec::with_capacity(NM + 2);
            t.push(TAG_FETCH);
            t.extend(m.iter().map(|&v| Fe::t32(v)));
            t.push(Fe::ZERO);
            p *= bus.fp(&t);
        }
        p
    }
}

impl Air for RomAir {
    fn name(&self) -> &'static str {
        "rom"
    }
    fn log_rows(&self) -> usize {
        self.log_rows
    }
    fn n_committed(&self) -> usize {
        1 // last fetch timestamp
    }
    fn public_cols(&self) -> Vec<Vec<Fe>> {
        let len = 1usize << self.log_rows;
        let mut cols = vec![vec![Fe::ZERO; len]; NM + 1];
        for (x, m) in self.micro.iter().enumerate() {
            cols[0][x] = Fe::ONE;
            for k in 0..NM {
                cols[1 + k][x] = Fe::t32(m[k]);
            }
        }
        cols
    }
    fn degree(&self) -> usize {
        2
    }
    fn eval(&self, r: &Row, acc: &mut Acc) {
        acc.push(r.p[0].not() * r.c[0]); // padding rows hold 0
    }
    fn leaf_degree(&self, side: Side) -> usize {
        if side == Side::Read { 2 } else { 0 }
    }
    fn leaf(&self, r: &Row, bus: &Bus, _side: Side) -> Fe {
        let mut t = Vec::with_capacity(NM + 2);
        t.push(TAG_FETCH);
        t.extend_from_slice(&r.p[1..1 + NM]);
        t.push(r.c[0]);
        bus.gated(r.p[0], &t)
    }
}

/// One 8-byte word of guest memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Word {
    pub addr: u32,
    pub init: u64,
    pub fin: u64,
    pub writable: bool,
}

pub struct MemAir {
    pub log_rows: usize,
    pub words: Vec<Word>,
}

impl MemAir {
    pub fn init_product(&self, bus: &Bus) -> Fe {
        let mut p = Fe::ONE;
        for w in &self.words {
            p *= bus.fp(&[
                TAG_MEM,
                Fe::t32(w.addr),
                Fe::t32(w.init as u32),
                Fe::t32((w.init >> 32) as u32),
                Fe::bit(w.writable),
                Fe::ZERO,
            ]);
        }
        p
    }
}

impl Air for MemAir {
    fn name(&self) -> &'static str {
        "ram"
    }
    fn log_rows(&self) -> usize {
        self.log_rows
    }
    fn n_committed(&self) -> usize {
        1 // last access timestamp
    }
    fn public_cols(&self) -> Vec<Vec<Fe>> {
        let len = 1usize << self.log_rows;
        let mut cols = vec![vec![Fe::ZERO; len]; 5];
        for (x, w) in self.words.iter().enumerate() {
            cols[0][x] = Fe::ONE;
            cols[1][x] = Fe::t32(w.addr);
            cols[2][x] = Fe::t32(w.fin as u32);
            cols[3][x] = Fe::t32((w.fin >> 32) as u32);
            cols[4][x] = Fe::bit(w.writable);
        }
        cols
    }
    fn degree(&self) -> usize {
        2
    }
    fn eval(&self, r: &Row, acc: &mut Acc) {
        acc.push(r.p[0].not() * r.c[0]);
    }
    fn leaf_degree(&self, side: Side) -> usize {
        if side == Side::Read { 2 } else { 0 }
    }
    fn leaf(&self, r: &Row, bus: &Bus, _side: Side) -> Fe {
        bus.gated(r.p[0], &[TAG_MEM, r.p[1], r.p[2], r.p[3], r.p[4], r.c[0]])
    }
}

/// Writable data pages: tracks the copy-on-write "dirty" bit that drives gas charges.
pub struct PageAir {
    pub log_rows: usize,
    /// (page base address, dirty before, dirty after)
    pub pages: Vec<(u32, bool, bool)>,
}

impl PageAir {
    pub fn init_product(&self, bus: &Bus) -> Fe {
        let mut p = Fe::ONE;
        for &(a, d0, _) in &self.pages {
            p *= bus.fp(&[TAG_PAGE, Fe::t32(a), Fe::bit(d0), Fe::ZERO]);
        }
        p
    }
}

impl Air for PageAir {
    fn name(&self) -> &'static str {
        "pages"
    }
    fn log_rows(&self) -> usize {
        self.log_rows
    }
    fn n_committed(&self) -> usize {
        1
    }
    fn public_cols(&self) -> Vec<Vec<Fe>> {
        let len = 1usize << self.log_rows;
        let mut cols = vec![vec![Fe::ZERO; len]; 3];
        for (x, &(a, _, d)) in self.pages.iter().enumerate() {
            cols[0][x] = Fe::ONE;
            cols[1][x] = Fe::t32(a);
            cols[2][x] = Fe::bit(d);
        }
        cols
    }
    fn degree(&self) -> usize {
        2
    }
    fn eval(&self, r: &Row, acc: &mut Acc) {
        acc.push(r.p[0].not() * r.c[0]);
    }
    fn leaf_degree(&self, side: Side) -> usize {
        if side == Side::Read { 2 } else { 0 }
    }
    fn leaf(&self, r: &Row, bus: &Bus, _side: Side) -> Fe {
        bus.gated(r.p[0], &[TAG_PAGE, r.p[1], r.p[2], r.c[0]])
    }
}

/// Memory words written by host calls (public transcript). Each write is an offline
/// memory-checking access at the host call's timestamp: it consumes the word's previous
/// version (read at an earlier time, proven `< t`) and produces the new one.
pub struct HostMemAir {
    pub log_rows: usize,
    pub l: usize,
    /// (word address, new value, row/timestamp of the host call)
    pub writes: Vec<(u32, u64, usize)>,
}

pub const HM_OLD_LO: usize = 0;
pub const HM_OLD_HI: usize = 1;
pub const HM_WF: usize = 2;
pub const HM_P: usize = 3;

impl Air for HostMemAir {
    fn name(&self) -> &'static str {
        "hostmem"
    }
    fn log_rows(&self) -> usize {
        self.log_rows
    }
    fn n_committed(&self) -> usize {
        3 + 3 * self.l
    }
    fn public_cols(&self) -> Vec<Vec<Fe>> {
        let len = 1usize << self.log_rows;
        let mut cols = vec![vec![Fe::ZERO; len]; 5 + self.l];
        for (x, &(a, v, t)) in self.writes.iter().enumerate() {
            cols[0][x] = Fe::ONE;
            cols[1][x] = Fe::t32(a);
            cols[2][x] = Fe::t32(v as u32);
            cols[3][x] = Fe::t32((v >> 32) as u32);
            cols[4][x] = Fe::t32(t as u32);
            for i in 0..self.l {
                cols[5 + i][x] = Fe::bit((t >> i) & 1 == 1);
            }
        }
        cols
    }
    fn degree(&self) -> usize {
        3
    }
    fn eval(&self, r: &Row, acc: &mut Acc) {
        let v = r.p[0];
        let l = self.l;
        for i in HM_WF..3 + 3 * l {
            acc.push(v * r.c[i] * r.c[i].not());
        }
        crate::cpu::range_lt(
            acc,
            v,
            &r.c[HM_P..HM_P + l],
            &r.c[HM_P + l..HM_P + 2 * l],
            &r.c[HM_P + 2 * l..HM_P + 3 * l],
            &r.p[5..5 + l],
        );
    }
    fn leaf_degree(&self, _side: Side) -> usize {
        2
    }
    fn leaf(&self, r: &Row, bus: &Bus, side: Side) -> Fe {
        let v = r.p[0];
        match side {
            Side::Write => bus.gated(v, &[TAG_MEM, r.p[1], r.p[2], r.p[3], r.c[HM_WF], r.p[4]]),
            Side::Read => {
                let p = crate::field::pack(&r.c[HM_P..HM_P + self.l]);
                bus.gated(v, &[TAG_MEM, r.p[1], r.c[HM_OLD_LO], r.c[HM_OLD_HI], r.c[HM_WF], p])
            }
        }
    }
}
