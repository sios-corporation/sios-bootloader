use crate::boot::config::MAX_BOOT_ENTRIES;

use ed25519_dalek::{Signature, VerifyingKey};

use sha2::{Digest, Sha256};

pub const TAG: &[u8; 8] = b"SIOS-L01";

pub const MAX: usize = 40 + 36 * MAX_BOOT_ENTRIES + 64;

pub fn record(id: u32, kernel: &[u8], initrd: &[u8], cmd: &str) -> [u8; 36] {
    let mut out = [0; 36];

    out[..4].copy_from_slice(&id.to_le_bytes());

    out[4..].copy_from_slice(
        &Sha256::new()
            .chain_update(Sha256::digest(kernel))
            .chain_update(Sha256::digest(initrd))
            .chain_update(cmd.as_bytes())
            .finalize(),
    );

    out
}

pub fn verify(key: &VerifyingKey, config: &[u8], data: &[u8]) -> bool {
    if !(104..=MAX).contains(&data.len()) || (data.len() - 104) % 36 != 0 {
        return false;
    }

    let (body, sig) = data.split_at(data.len() - 64);

    body.starts_with(TAG)
        && body[8..40] == Sha256::digest(config)[..]
        && Signature::from_slice(sig)
            .is_ok_and(|signature| key.verify_strict(body, &signature).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn signed_bundle() {
        let sk = SigningKey::from_bytes(&[1; 32]);

        let key = sk.verifying_key();

        let r = record(1, b"k", b"i", "rw");

        let mut data = TAG.to_vec();

        data.extend(Sha256::digest(b"cfg"));

        data.extend(r);

        data.extend(sk.sign(&data).to_bytes());

        assert!(verify(&key, b"cfg", &data));

        assert!(!verify(&key, b"bad", &data));

        for other in [
            record(2, b"k", b"i", "rw"),
            record(1, b"x", b"i", "rw"),
            record(1, b"k", b"x", "rw"),
            record(1, b"k", b"i", "ro"),
        ] {
            assert_ne!(r, other);
        }

        for i in 0..data.len() {
            assert!(!verify(&key, b"cfg", &data[..i],));

            data[i] ^= 1;

            assert!(!verify(&key, b"cfg", &data,));

            data[i] ^= 1;
        }
    }
}
