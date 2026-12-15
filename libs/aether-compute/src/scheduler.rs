use crate::*;
use alloc::vec::Vec;

pub fn find_workers(_function_hash: [u8; 32], _count: usize) -> Result<Vec<Identity>> {
    Err(ComputeError::NoAvailableWorker)
}
