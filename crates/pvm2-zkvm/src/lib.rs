//! Sound zkVM for PVM2 programs (RV64EM subset), built on Ligerito.
//!
//! Every executed step is constrained (no spot checks); memory, register, instruction-fetch
//! and coprocessor consistency are enforced by multiset arguments; every prover claim is
//! bound to a single Ligerito polynomial commitment.

pub mod engine;
pub mod field;
pub mod gkr;
pub mod sumcheck;

#[cfg(test)]
mod engine_tests;
pub mod cpu;
pub mod md;
pub mod micro;
pub mod tables;
pub mod vm;
#[cfg(test)]
mod vm_tests;
pub mod zb;
pub mod cbuild;
pub mod reference;
