use crate::Result;
use crate::TransportError;
use aether_crypto::util::ct_eq;

/// Direction of an encrypted channel.
///
/// Both peers share one session key, so the nonce must also encode who is
/// sending. Without this byte the two peers would encrypt different plaintexts
/// under the same key and nonce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Direction {
    InitiatorToResponder = 0,
    ResponderToInitiator = 1,
}

impl Direction {
    pub fn from_is_initiator(is_initiator: bool) -> Self {
        if is_initiator {
            Direction::InitiatorToResponder
        } else {
            Direction::ResponderToInitiator
        }
    }

    pub fn peer(self) -> Self {
        match self {
            Direction::InitiatorToResponder => Direction::ResponderToInitiator,
            Direction::ResponderToInitiator => Direction::InitiatorToResponder,
        }
    }

    pub fn as_byte(self) -> u8 {
        self as u8
    }
}

pub const NONCE_BYTES: usize = 24;
pub const TAG_BYTES: usize = 16;

/// Derive the 24-byte XChaCha20 nonce for one record.
///
/// Layout: `[direction: 1][counter: 8, little endian][zero: 15]`. The
/// direction byte gives each direction its own nonce space even though both
/// directions share the session key.
pub fn nonce_for(direction: Direction, counter: u64) -> [u8; NONCE_BYTES] {
    let mut nonce = [0u8; NONCE_BYTES];
    nonce[0] = direction.as_byte();
    nonce[1..9].copy_from_slice(&counter.to_le_bytes());
    nonce
}

pub struct EncryptedChannel {
    key: [u8; 32],
    send_direction: Direction,
    recv_direction: Direction,
    send_counter: u64,
    recv_counter: u64,
}

impl EncryptedChannel {
    pub fn new(session_key: [u8; 32], local_direction: Direction) -> Self {
        EncryptedChannel {
            key: session_key,
            send_direction: local_direction,
            recv_direction: local_direction.peer(),
            send_counter: 0,
            recv_counter: 0,
        }
    }

    /// Encrypt one record as `[nonce][ciphertext][tag]`.
    pub fn encrypt(&mut self, plaintext: &[u8], out: &mut [u8]) -> Result<usize> {
        let required = NONCE_BYTES + plaintext.len() + TAG_BYTES;
        if out.len() < required {
            return Err(TransportError::PacketTooLarge);
        }

        let nonce = nonce_for(self.send_direction, self.send_counter);
        let aead = aether_crypto::aead::XChaCha20Poly1305::new(&self.key);
        let tag = aead.encrypt(
            &nonce,
            &[],
            plaintext,
            &mut out[NONCE_BYTES..NONCE_BYTES + plaintext.len()],
        );
        out[..NONCE_BYTES].copy_from_slice(&nonce);
        out[NONCE_BYTES + plaintext.len()..required].copy_from_slice(&tag);

        self.send_counter = self
            .send_counter
            .checked_add(1)
            .ok_or(TransportError::InvalidState)?;
        Ok(required)
    }

    /// Decrypt one record after checking that its nonce is the next expected
    /// nonce for the peer's direction. The recorded nonce is never trusted.
    pub fn decrypt(&mut self, record: &[u8], out: &mut [u8]) -> Result<usize> {
        if record.len() < NONCE_BYTES + TAG_BYTES {
            return Err(TransportError::InvalidMessage);
        }

        let expected = nonce_for(self.recv_direction, self.recv_counter);
        if !ct_eq(&record[..NONCE_BYTES], &expected) {
            return Err(TransportError::DecryptionFailed);
        }

        let mut tag = [0u8; TAG_BYTES];
        tag.copy_from_slice(&record[record.len() - TAG_BYTES..]);
        let ciphertext = &record[NONCE_BYTES..record.len() - TAG_BYTES];
        if out.len() < ciphertext.len() {
            return Err(TransportError::PacketTooLarge);
        }

        let aead = aether_crypto::aead::XChaCha20Poly1305::new(&self.key);
        if !aead.decrypt(&expected, &[], ciphertext, &tag, out) {
            return Err(TransportError::DecryptionFailed);
        }

        self.recv_counter = self
            .recv_counter
            .checked_add(1)
            .ok_or(TransportError::InvalidState)?;
        Ok(ciphertext.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_never_share_a_nonce_for_the_same_sequence_number() {
        for counter in 0..4096u64 {
            let initiator = nonce_for(Direction::InitiatorToResponder, counter);
            let responder = nonce_for(Direction::ResponderToInitiator, counter);
            assert_ne!(
                initiator, responder,
                "directions produced the same nonce for counter {counter}"
            );
            assert_eq!(initiator[0], 0);
            assert_eq!(responder[0], 1);
            assert_eq!(&initiator[1..9], &counter.to_le_bytes());
            assert_eq!(&responder[1..9], &counter.to_le_bytes());
        }
    }

    #[test]
    fn opposite_directions_encrypt_and_decrypt_independently() {
        let key = [0x5a; 32];
        let mut initiator = EncryptedChannel::new(key, Direction::InitiatorToResponder);
        let mut responder = EncryptedChannel::new(key, Direction::ResponderToInitiator);

        let mut record_i = [0u8; 64];
        let mut record_r = [0u8; 64];
        let len_i = initiator.encrypt(b"hello", &mut record_i).unwrap();
        let len_r = responder.encrypt(b"hello", &mut record_r).unwrap();
        let record_i = &record_i[..len_i];
        let record_r = &record_r[..len_r];

        assert_ne!(&record_i[..NONCE_BYTES], &record_r[..NONCE_BYTES]);
        assert_ne!(&record_i[NONCE_BYTES..], &record_r[NONCE_BYTES..]);

        let mut plaintext = [0u8; 16];
        let len = responder.decrypt(record_i, &mut plaintext).unwrap();
        assert_eq!(&plaintext[..len], b"hello");

        plaintext.fill(0);
        let len = initiator.decrypt(record_r, &mut plaintext).unwrap();
        assert_eq!(&plaintext[..len], b"hello");

        // A channel must not accept a record sent in its own direction.
        assert_eq!(
            responder.decrypt(record_r, &mut plaintext),
            Err(TransportError::DecryptionFailed)
        );
    }

    #[test]
    fn nonce_is_checked_and_replay_is_rejected() {
        let key = [0x33; 32];
        let mut sender = EncryptedChannel::new(key, Direction::InitiatorToResponder);
        let mut receiver = EncryptedChannel::new(key, Direction::ResponderToInitiator);

        let mut first = [0u8; 64];
        let mut second = [0u8; 64];
        let first_len = sender.encrypt(b"one", &mut first).unwrap();
        let second_len = sender.encrypt(b"two", &mut second).unwrap();
        let first = &first[..first_len];
        let second = &second[..second_len];

        let mut plaintext = [0u8; 16];
        assert_eq!(receiver.decrypt(first, &mut plaintext).unwrap(), 3);

        // Replaying the first record is rejected because its nonce is no longer
        // the expected one.
        assert_eq!(
            receiver.decrypt(first, &mut plaintext),
            Err(TransportError::DecryptionFailed)
        );

        assert_eq!(receiver.decrypt(second, &mut plaintext).unwrap(), 3);
        assert_eq!(&plaintext[..3], b"two");
    }

    #[test]
    fn tampered_nonce_and_short_buffers_are_rejected() {
        let key = [0x77; 32];
        let mut sender = EncryptedChannel::new(key, Direction::InitiatorToResponder);
        let mut receiver = EncryptedChannel::new(key, Direction::ResponderToInitiator);

        let mut record = [0u8; 64];
        let len = sender.encrypt(b"payload", &mut record).unwrap();
        record[0] ^= 0x80;
        let mut plaintext = [0u8; 32];
        assert_eq!(
            receiver.decrypt(&record[..len], &mut plaintext),
            Err(TransportError::DecryptionFailed)
        );

        let mut sender = EncryptedChannel::new(key, Direction::InitiatorToResponder);
        let mut receiver = EncryptedChannel::new(key, Direction::ResponderToInitiator);
        let len = sender.encrypt(b"payload", &mut record).unwrap();
        let mut small = [0u8; 4];
        assert_eq!(
            receiver.decrypt(&record[..len], &mut small),
            Err(TransportError::PacketTooLarge)
        );

        let mut too_small = [0u8; 8];
        assert_eq!(
            sender.encrypt(b"payload", &mut too_small),
            Err(TransportError::PacketTooLarge)
        );
    }
}
