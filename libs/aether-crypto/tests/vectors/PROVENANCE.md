# NIST ACVP fixture provenance

These fixtures contain unmodified field values extracted from the official NIST
ACVP-Server generated test-vector repository. They are not implementation output.

Upstream commit: 975de31eb83d87039ec88934fdc47d8c312b892d
Upstream tree: https://github.com/usnistgov/ACVP-Server/tree/975de31eb83d87039ec88934fdc47d8c312b892d/gen-val/json-files
Retrieved: 2025-01-06 (UTC) via HTTPS from raw.githubusercontent.com.
Specification: FIPS 203 (https://doi.org/10.6028/NIST.FIPS.203), final 2025-01-06.
Specification: FIPS 204 (https://doi.org/10.6028/NIST.FIPS.204), final 2025-01-06.

## Verification performed

Every source JSON hash below was recomputed from the upstream commit with
`sha256sum`, and every `name=value` field in every `.rsp` file was compared
programmatically against the corresponding upstream `tcId`/`tgId`/`vsId` entry.
All 11 fixtures matched their upstream source. The two NIST specification PDFs
were downloaded from `nvlpubs.nist.gov` and hashed locally.

Specification PDFs (SHA-256, `nvlpubs.nist.gov/nistpubs/FIPS/`):
- NIST.FIPS.203.pdf: fe1f12f32a7e44ec9fdebbf400cda843a40b506dee676725234dc6f7923b6cac
- NIST.FIPS.204.pdf: 1d4f2baae9472233393960a8e64c1637bbf5061454e72dd806d2f1841b24cd68

Upstream source file hashes (SHA-256):
- ML-KEM-keyGen-FIPS203/internalProjection.json: d7a62a2c3476957f56dd8d24f9004ea6776ccfe995ffe71a65bb9506dc9c7b1b
- ML-KEM-encapDecap-FIPS203/internalProjection.json: a556952ce869bb89c3a3196a701dad89647c193a34c86eafb61a9d710d5b810f
- ML-DSA-keyGen-FIPS204/internalProjection.json: e67ee6540d40e11506c3c4e3b1f79fc1cefcd49820db99fc61f87cc8ba463baf
- ML-DSA-sigGen-FIPS204/internalProjection.json: 72dcaf5f69853ca267ccd16af9cb40949786aca0fcfbf05d1ebeba132b93af22
- ML-DSA-sigVer-FIPS204/internalProjection.json: 47cdd6314c7f746d02421ffcba89d4dbc7bb875ac49e07a029fdfc26fba55437

## Selections

- ML-KEM-keyGen-FIPS203 (d7a62a2c...):
  ml_kem_1024_keygen_tc51.rsp: vsId=42, tgId=3, tcId=51, parameterSet=ML-KEM-1024, testType=AFT
- ML-KEM-encapDecap-FIPS203 (a556952c...):
  ml_kem_1024_encapsulation_tc51.rsp: vsId=42, tgId=3, tcId=51, function=encapsulation, testType=AFT
- ML-KEM-encapDecap-FIPS203 (a556952c...):
  ml_kem_1024_decapsulation_tc97.rsp: vsId=42, tgId=6, tcId=97, function=decapsulation, testType=VAL
- ML-KEM-encapDecap-FIPS203 (a556952c...):
  ml_kem_1024_modified_ciphertext_tc96.rsp: vsId=42, tgId=6, tcId=96, function=decapsulation, testType=VAL
- ML-DSA-keyGen-FIPS204 (e67ee654...):
  ml_dsa_87_keygen_tc51.rsp: vsId=42, tgId=3, tcId=51, parameterSet=ML-DSA-87, testType=AFT
- ML-DSA-sigGen-FIPS204 (72dcaf5f...):
  ml_dsa_87_pure_deterministic_tc61.rsp: vsId=42, tgId=5, tcId=61, deterministic=true, signatureInterface=external, preHash=pure
- ML-DSA-sigGen-FIPS204 (72dcaf5f...):
  ml_dsa_87_pure_hedged_tc241.rsp: vsId=42, tgId=17, tcId=241, deterministic=false, signatureInterface=external, preHash=pure
- ML-DSA-sigVer-FIPS204 (47cdd631...):
  ml_dsa_87_pure_verify_tc63.rsp: vsId=42, tgId=5, tcId=63, signatureInterface=external, preHash=pure
- ML-DSA-sigVer-FIPS204 (47cdd631...):
  ml_dsa_87_modified_message_tc61.rsp: vsId=42, tgId=5, tcId=61, signatureInterface=external, preHash=pure
- ML-DSA-sigVer-FIPS204 (47cdd631...):
  ml_dsa_87_internal_verify_tc168.rsp: vsId=42, tgId=12, tcId=168, signatureInterface=internal, preHash=none
- ML-DSA-sigVer-FIPS204 (47cdd631...):
  ml_dsa_87_modified_hint_tc166.rsp: vsId=42, tgId=12, tcId=166, signatureInterface=internal, preHash=none

## Conformance status at this commit

ML-KEM-1024 (`tests/ml_kem_nist.rs`) passes all four checks against the official
fixtures: key generation, deterministic encapsulation, valid decapsulation, and
implicit-rejection decapsulation of a modified ciphertext.

ML-DSA-87 (`tests/ml_dsa_nist.rs`) passes all eight checks against the selected
official fixtures:

- Key generation matches the official vector exactly.
- Deterministic and hedged signature generation reproduce the official
  signatures.
- External verification accepts the official valid signature.
- Internal-interface verification accepts the official valid signature.
- The official modified-message and modified-hint cases are rejected.
- A local roundtrip remains as a regression check.

Root causes identified while adding the fixtures:

1. Key generation hashed a zero-padded 64-byte buffer instead of FIPS 204's
   32-byte `xi || k || l` input, and derived a 96-byte expansion instead of 128.
2. `tr` was 32 bytes and placed after the secret vectors; FIPS 204 uses a
   64-byte `tr = H(pk, 64)` stored immediately after `rho || K`.
3. `ExpandA` absorbed a single little-endian `u16` nonce instead of
   `rho || column || row` as separate bytes.
4. `ExpandS` absorbed a one-byte nonce instead of a two-byte little-endian one.
5. ML-DSA-87 constants were wrong: `omega` was 80 instead of 75 and `c~` was 32
   bytes instead of 64.
6. `decompose` used a rounded `2^30 / gamma2` factor instead of the FIPS 204
   constant `1025 / 2^22`.
7. `ExpandMask` absorbed `nonce + i` instead of `L * nonce + i` for each
   polynomial.

All seven are fixed. The suite now exercises every captured fixture, including
the negative and internal-interface cases.

## License and attribution

NIST-developed software and data are supplied as a public service. The
ACVP-Server README permits use, copying, distribution, and modification,
requires preservation of its notice and acknowledgment of NIST, and provides
the material AS IS without warranty. NIST employee work is not subject to
copyright protection in the United States. The complete notice is reproduced
in NIST-LICENSE.txt. Fixture extraction changed only representation: selected
JSON fields were written as `name=value` hexadecimal/text lines; no field value
or expected result was changed.

## Fixture coverage

All eleven captured fixtures are wired into tests:

- Four ML-KEM-1024 fixtures in `tests/ml_kem_nist.rs`.
- One ML-DSA-87 key-generation fixture in `tests/ml_dsa_nist.rs`.
- Two ML-DSA-87 signature-generation fixtures in `tests/ml_dsa_nist.rs`.
- Two ML-DSA-87 external-interface signature-verification fixtures, one valid
  and one modified-message negative, in `tests/ml_dsa_nist.rs`.
- Two ML-DSA-87 internal-interface signature-verification fixtures, one valid
  and one modified-hint negative. These call the test-only `verify_internal`
  entry point.

The negative fixtures must be cited only as rejection evidence. Passing them
does not replace a full ACVP run or an independent review.

