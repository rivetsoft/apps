//! How secrets travel on the bus, per session: `plain`, or
//! `dh-ietf1024-sha256-aes128-cbc-pkcs7` as the Secret Service spec defines it: Diffie-Hellman in
//! RFC 2409's second Oakley group (generator 2), the shared secret through HKDF-SHA-256 (no salt,
//! no info) to a 128-bit key, and each secret in AES-128-CBC with PKCS#7 padding under a random
//! 16-byte IV, which travels as the secret's parameters. Public keys are big-endian bytes.
//!
//! It keeps secrets from a passive reader of the bus, as the spec intends, not from an active one.

use aes::cipher::block_padding::Pkcs7;
use aes::cipher::{BlockModeDecrypt, BlockModeEncrypt, KeyIvInit};
use crypto_bigint::modular::{FixedMontyForm, FixedMontyParams};
use crypto_bigint::{Odd, U1024};
use zeroize::{Zeroize, Zeroizing};

pub const PLAIN: &str = "plain";
pub const DH: &str = "dh-ietf1024-sha256-aes128-cbc-pkcs7";

/// RFC 2409, 6.2: the 1024-bit MODP group's prime.
const PRIME: &str = "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7EDEE386BFB5A899FA5AE9F24117C4B1FE649286651ECE65381FFFFFFFFFFFFFFFF";
const BYTES: usize = 128;

/// One session's way of encoding secrets.
pub enum Transport {
    Plain,
    Aes(Zeroizing<[u8; 16]>),
}

impl std::fmt::Debug for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Transport::Plain => "Plain",
            Transport::Aes(_) => "Aes",
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// An algorithm this service doesn't know.
    Unsupported,
    /// The client's input isn't a usable public key.
    BadInput,
}

fn prime() -> U1024 {
    U1024::from_be_hex(PRIME)
}

/// Opens a session: what goes back to the client, and the transport.
pub fn open(algorithm: &str, input: &[u8]) -> Result<(Vec<u8>, Transport), Refused> {
    match algorithm {
        PLAIN => Ok((Vec::new(), Transport::Plain)),
        DH => {
            let mut private = Zeroizing::new([0u8; BYTES]);
            getrandom::fill(&mut private[..]).expect("the system's random number generator failed");
            let (public, key) = agree(&private, input)?;
            Ok((public, Transport::Aes(key)))
        }
        _ => Err(Refused::Unsupported),
    }
}

/// The service's public key and the shared AES key, from the service's private exponent and the
/// client's public key. Refuses a client key outside 2..p-2, which would make the shared secret
/// one an onlooker could guess.
fn agree(private: &[u8; BYTES], client: &[u8]) -> Result<(Vec<u8>, Zeroizing<[u8; 16]>), Refused> {
    let digits = client.iter().position(|b| *b != 0).map(|at| &client[at..]).unwrap_or(&[]);
    if digits.len() > BYTES {
        return Err(Refused::BadInput);
    }
    let mut padded = [0u8; BYTES];
    padded[BYTES - digits.len()..].copy_from_slice(digits);
    let theirs = U1024::from_be_slice(&padded);
    let p = prime();
    let two = U1024::from_u8(2);
    if theirs < two || theirs > p.wrapping_sub(&two) {
        return Err(Refused::BadInput);
    }
    let params = FixedMontyParams::new_vartime(Odd::new(p).expect("the prime is odd"));
    let mut exponent = U1024::from_be_slice(private);
    let public = FixedMontyForm::new(&two, &params).pow(&exponent).retrieve();
    let mut shared = FixedMontyForm::new(&theirs, &params).pow(&exponent).retrieve();
    exponent.zeroize();
    let mut shared_bytes = Zeroizing::new(shared.to_be_bytes());
    shared.zeroize();
    let mut key = Zeroizing::new([0u8; 16]);
    hkdf::Hkdf::<sha2::Sha256>::new(None, shared_bytes.as_ref()).expand(&[], &mut key[..]).expect("16 bytes is a valid HKDF length");
    shared_bytes.as_mut().zeroize();
    let public = public.to_be_bytes();
    let public: &[u8] = public.as_ref();
    let start = public.iter().position(|b| *b != 0).unwrap_or(public.len() - 1);
    Ok((public[start..].to_vec(), key))
}

impl Transport {
    /// A secret for the bus: its parameters and value.
    pub fn encode(&self, secret: &[u8]) -> (Vec<u8>, Vec<u8>) {
        match self {
            Transport::Plain => (Vec::new(), secret.to_vec()),
            Transport::Aes(key) => {
                let mut iv = [0u8; 16];
                getrandom::fill(&mut iv).expect("the system's random number generator failed");
                let mut buf = Zeroizing::new(vec![0u8; (secret.len() / 16 + 1) * 16]);
                buf[..secret.len()].copy_from_slice(secret);
                let sealed = cbc::Encryptor::<aes::Aes128>::new((&**key).into(), &iv.into()).encrypt_padded::<Pkcs7>(&mut buf, secret.len()).expect("the buffer has room for the padding").to_vec();
                (iv.to_vec(), sealed)
            }
        }
    }

    /// A secret from the bus, or `None` when it doesn't decode.
    pub fn decode(&self, parameters: &[u8], value: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        match self {
            Transport::Plain => Some(Zeroizing::new(value.to_vec())),
            Transport::Aes(key) => {
                let iv: [u8; 16] = parameters.try_into().ok()?;
                if value.is_empty() || value.len() % 16 != 0 {
                    return None;
                }
                let mut buf = Zeroizing::new(value.to_vec());
                let plain = cbc::Decryptor::<aes::Aes128>::new((&**key).into(), &iv.into()).decrypt_padded::<Pkcs7>(&mut buf).ok()?;
                Some(Zeroizing::new(plain.to_vec()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_reach_the_same_key() {
        let a = [3u8; BYTES];
        let b = [9u8; BYTES];
        let (a_public, _) = agree(&a, &[2]).unwrap();
        let (b_public, b_key) = agree(&b, &a_public).unwrap();
        let (_, a_key) = agree(&a, &b_public).unwrap();
        assert_eq!(*a_key, *b_key);
        assert!(a_public.len() <= BYTES && a_public[0] != 0);
    }

    #[test]
    fn useless_client_keys_are_refused() {
        let k = [5u8; BYTES];
        assert_eq!(agree(&k, &[]).unwrap_err(), Refused::BadInput);
        assert_eq!(agree(&k, &[1]).unwrap_err(), Refused::BadInput);
        assert_eq!(agree(&k, &[0, 0, 1]).unwrap_err(), Refused::BadInput);
        let p = prime().to_be_bytes();
        assert_eq!(agree(&k, p.as_ref()).unwrap_err(), Refused::BadInput);
        let p_minus_one = prime().wrapping_sub(&U1024::ONE).to_be_bytes();
        assert_eq!(agree(&k, p_minus_one.as_ref()).unwrap_err(), Refused::BadInput);
        assert_eq!(agree(&k, &[1u8; BYTES + 1]).unwrap_err(), Refused::BadInput);
        // Leading zeros are only padding.
        let mut padded = vec![0u8; 4];
        padded.push(2);
        assert!(agree(&k, &padded).is_ok());
        assert_eq!(open("rot13", &[]).unwrap_err(), Refused::Unsupported);
    }

    #[test]
    fn secrets_round_trip_and_tampering_is_refused() {
        let t = Transport::Aes(Zeroizing::new([7u8; 16]));
        for secret in [&b""[..], b"x", b"exactly sixteen!", b"a longer secret than one block"] {
            let (iv, value) = t.encode(secret);
            assert_eq!(iv.len(), 16);
            assert_eq!(value.len() % 16, 0);
            assert_ne!(value, secret);
            assert_eq!(&t.decode(&iv, &value).unwrap()[..], secret);
        }
        let (iv, value) = t.encode(b"secret");
        assert!(t.decode(&iv[..15], &value).is_none());
        assert!(t.decode(&iv, &value[..15]).is_none());
        assert!(t.decode(&iv, &[]).is_none());
        assert_eq!(&Transport::Plain.decode(&[], b"plain").unwrap()[..], b"plain");
    }
}
