#![no_std]
// Indexed loops mirror the reference NTT/sample pseudocode; the loop index
// is part of the algorithm (butterfly strides, bit positions), so
// `needless_range_loop` does not apply here.
#![allow(clippy::needless_range_loop)]

extern crate alloc;

pub mod aead;
pub mod dilithium;
pub mod kyber;
pub mod util;

#[cfg(test)]
mod gcm_vectors;
