use crate::*;
use aether_identity::Identity;
use alloc::vec::Vec;

pub fn needs_repair(_ref: &BlockRef) -> bool {
    false
}

pub fn find_replacements(_missing: &[Identity]) -> Result<Vec<Identity>> {
    Err(DistStoreError::NotEnoughPeers)
}
