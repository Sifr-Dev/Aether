//! ML-DSA-87 conformance checks against official NIST ACVP fixtures.
//!
//! These fixtures are unmodified field values from the NIST ACVP-Server
//! repository; see `vectors/PROVENANCE.md` for the upstream commit and the
//! per-file selections.
//!
//! Status is deliberately split and honest about what is proven:
//!
//! * Key generation conforms to FIPS 204 and is asserted against the official
//!   vector.
//! * Deterministic and hedged signature generation reproduce the official
//!   results.
//! * Verification accepts an official valid signature and rejects the official
//!   modified-message and modified-hint cases.
//!
//! A roundtrip test remains as a regression check, but it is no longer the only
//! evidence for sign/verify agreement.

use aether_crypto::dilithium;

struct Vector {
    input: &'static str,
}

impl Vector {
    fn new(input: &'static str) -> Self {
        Self { input }
    }

    fn text(&self, name: &str) -> &'static str {
        self.input
            .lines()
            .filter(|line| !line.starts_with('#'))
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
            .unwrap_or_else(|| panic!("missing vector field {name}"))
    }

    fn bytes(&self, name: &str) -> std::vec::Vec<u8> {
        let hex = self.text(name);
        assert_eq!(hex.len() % 2, 0, "odd-length hex field {name}");
        (0..hex.len())
            .step_by(2)
            .map(|offset| {
                u8::from_str_radix(&hex[offset..offset + 2], 16)
                    .unwrap_or_else(|_| panic!("invalid hex field {name}"))
            })
            .collect()
    }

    fn array<const N: usize>(&self, name: &str) -> [u8; N] {
        let bytes = self.bytes(name);
        assert_eq!(bytes.len(), N, "wrong length for vector field {name}");
        let mut output = [0; N];
        output.copy_from_slice(&bytes);
        output
    }
}

/// FIPS 204 Algorithm 6 (ML-DSA.KeyGen_internal) must reproduce the official
/// public and secret key from the 32-byte `xi` seed.
#[test]
fn official_ml_dsa_87_key_generation_matches_nist() {
    let vector = Vector::new(include_str!("vectors/ml_dsa_87_keygen_tc51.rsp"));
    let xi = vector.bytes("seed");
    assert_eq!(xi.len(), 32, "FIPS 204 seeds key generation with 32 bytes");

    // The public API accepts the legacy 64-byte buffer; only the first 32 bytes
    // are the FIPS 204 seed and the remainder is ignored.
    let mut seed = [0u8; 64];
    seed[..32].copy_from_slice(&xi);
    let keypair = dilithium::generate_keypair(Some(&seed));

    assert_eq!(
        keypair.public_key.as_slice(),
        vector.bytes("pk"),
        "ACVP ML-DSA-87 keyGen public key"
    );
    assert_eq!(
        keypair.secret_key.as_slice(),
        vector.bytes("sk"),
        "ACVP ML-DSA-87 keyGen secret key"
    );
}

/// FIPS 204 Algorithm 7 (ML-DSA.Sign) with `rnd = 0` must reproduce the official
/// deterministic signature.
#[test]
fn official_ml_dsa_87_deterministic_signature_matches_nist() {
    let vector = Vector::new(include_str!("vectors/ml_dsa_87_pure_deterministic_tc61.rsp"));
    let sk: [u8; dilithium::SECRET_KEY_BYTES] = vector.array("sk");
    let message = vector.bytes("message");
    let context = vector.bytes("context");

    let signature = dilithium::sign_with_context(&sk, &message, &context);
    assert_eq!(
        signature.as_slice(),
        vector.bytes("signature"),
        "ACVP ML-DSA-87 deterministic signature"
    );

    // Deterministic signing must be reproducible.
    assert_eq!(
        signature,
        dilithium::sign_with_context(&sk, &message, &context),
        "deterministic signing must not depend on hidden state"
    );
}

/// FIPS 204 Algorithm 7 hedged signing must reproduce the official signature for
/// the published `rnd`.
#[test]
fn official_ml_dsa_87_hedged_signature_matches_nist() {
    let vector = Vector::new(include_str!("vectors/ml_dsa_87_pure_hedged_tc241.rsp"));
    let sk: [u8; dilithium::SECRET_KEY_BYTES] = vector.array("sk");
    let message = vector.bytes("message");
    let context = vector.bytes("context");
    let rnd: [u8; 32] = vector.array("rnd");

    let signature = dilithium::sign_with_context_and_rnd(&sk, &message, &context, &rnd);
    assert_eq!(
        signature.as_slice(),
        vector.bytes("signature"),
        "ACVP ML-DSA-87 hedged signature"
    );
}

/// FIPS 204 Algorithm 3 must accept an official valid signature.
#[test]
fn official_ml_dsa_87_valid_signature_verifies() {
    let vector = Vector::new(include_str!("vectors/ml_dsa_87_pure_verify_tc63.rsp"));
    let pk: [u8; dilithium::PUBLIC_KEY_BYTES] = vector.array("pk");
    let signature: [u8; dilithium::SIGNATURE_BYTES] = vector.array("signature");
    let message = vector.bytes("message");
    let context = vector.bytes("context");

    assert!(
        dilithium::verify_with_context(&pk, &message, &context, &signature),
        "official ML-DSA-87 signature must verify"
    );
}

/// FIPS 204 Algorithm 3 must reject a signature over a modified message.
#[test]
fn official_ml_dsa_87_modified_message_is_rejected() {
    let vector = Vector::new(include_str!("vectors/ml_dsa_87_modified_message_tc61.rsp"));
    let pk: [u8; dilithium::PUBLIC_KEY_BYTES] = vector.array("pk");
    let signature: [u8; dilithium::SIGNATURE_BYTES] = vector.array("signature");
    let message = vector.bytes("message");
    let context = vector.bytes("context");

    assert!(
        !dilithium::verify_with_context(&pk, &message, &context, &signature),
        "official ML-DSA-87 modified-message case must not verify"
    );
}

/// FIPS 204 Algorithm 8 must reject a signature with a modified hint.
#[test]
fn official_ml_dsa_87_modified_hint_is_rejected() {
    let vector = Vector::new(include_str!("vectors/ml_dsa_87_modified_hint_tc166.rsp"));
    let pk: [u8; dilithium::PUBLIC_KEY_BYTES] = vector.array("pk");
    let signature: [u8; dilithium::SIGNATURE_BYTES] = vector.array("signature");
    let message_prime = vector.bytes("message");

    assert!(
        !dilithium::verify_internal(&pk, &message_prime, &signature),
        "official ML-DSA-87 modified-hint case must not verify"
    );
}

/// FIPS 204 Algorithm 8 must accept an official valid internal-interface
/// signature.
#[test]
fn official_ml_dsa_87_internal_signature_verifies() {
    let vector = Vector::new(include_str!("vectors/ml_dsa_87_internal_verify_tc168.rsp"));
    let pk: [u8; dilithium::PUBLIC_KEY_BYTES] = vector.array("pk");
    let signature: [u8; dilithium::SIGNATURE_BYTES] = vector.array("signature");
    let message_prime = vector.bytes("message");

    assert!(
        dilithium::verify_internal(&pk, &message_prime, &signature),
        "official ML-DSA-87 internal-interface signature must verify"
    );
}

/// Regression check that a locally generated keypair signs and verifies. The
/// official-vector tests above, not this roundtrip, establish conformance.
#[test]
fn key_generation_and_signature_roundtrip() {
    let mut seed = [0u8; 64];
    for (index, byte) in seed.iter_mut().enumerate() {
        *byte = index as u8;
    }
    let keypair = dilithium::generate_keypair(Some(&seed));
    let message = b"aether ML-DSA-87 roundtrip";
    let signature = dilithium::sign(&keypair.secret_key, message);

    assert!(dilithium::verify(
        &keypair.public_key,
        message,
        &signature
    ));

    let wrong_message = b"aether ML-DSA-87 roundtrip!";
    assert!(!dilithium::verify(
        &keypair.public_key,
        wrong_message,
        &signature
    ));
}
