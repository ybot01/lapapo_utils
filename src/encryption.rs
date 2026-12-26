pub mod ed25519 {
    use crate::global_error::GlobalResult;
    use ed25519_dalek::ed25519::SignatureBytes;
    use ed25519_dalek::{SecretKey, Signature, SigningKey, VerifyingKey};

    pub fn get_ed25519_signing_key() -> SigningKey{
        loop{
            let signing_key = SigningKey::from_bytes(&crate::random::get_random_bytes());
            if !signing_key.verifying_key().is_weak() {return signing_key}
        }
    }

    pub fn verify_ed25519(message: &[u8], signature: &SignatureBytes, public_key: &SecretKey) -> GlobalResult<()>{
        Ok(VerifyingKey::from_bytes(public_key)?.verify_strict(message, &Signature::from_bytes(signature))?)
    }
}

pub mod x25519{
    use x25519_dalek::{EphemeralSecret, PublicKey};

    pub fn get_x25519_keys() -> (EphemeralSecret, PublicKey){
        let secret_key = EphemeralSecret::random();
        let public_key = PublicKey::from(&secret_key);
        (secret_key, public_key)
    }
}

pub mod chacha_cipher{
    use std::collections::HashSet;
    use std::sync::{Mutex, MutexGuard};
    use chacha20poly1305::{ChaCha20Poly1305, Key, KeyInit, Nonce};
    use chacha20poly1305::aead::Aead;
    use crate::global_error::{GlobalError, GlobalResult};

    type NonceBytes = [u8; 12];

    struct ChaChaCipherInner{
        cipher: ChaCha20Poly1305,
        nonce_counter: NonceBytes,
        other_used_nonces: HashSet<NonceBytes>
    }

    impl ChaChaCipherInner{
        fn get_nonce(&mut self) -> Nonce {
            for i in (0..self.nonce_counter.len()).rev(){
                if self.nonce_counter[i] == u8::MAX {self.nonce_counter[i] = 0}
                else{
                    self.nonce_counter[i] += 1;
                    break;
                }
            }
            Nonce::from(self.nonce_counter)
        }
    }

    pub struct ChaChaCipher(Mutex<ChaChaCipherInner>);

    impl ChaChaCipher {
        const MIDPOINT: NonceBytes = [128,0,0,0,0,0,0,0,0,0,0,0];

        pub fn new(self_temp_private_key: x25519_dalek::EphemeralSecret, other_temp_public_key: x25519_dalek::PublicKey) -> Self{
            let self_temp_public_key = x25519_dalek::PublicKey::from(&self_temp_private_key);
            Self(Mutex::new(ChaChaCipherInner{
                cipher: ChaCha20Poly1305::new(&Key::from(self_temp_private_key.diffie_hellman(&other_temp_public_key).to_bytes())),
                nonce_counter: if self_temp_public_key.to_bytes() < other_temp_public_key.to_bytes() {[0;12]} else {Self::MIDPOINT},
                other_used_nonces: HashSet::new()
            }))
        }

        fn get_inner(&self) -> MutexGuard<'_, ChaChaCipherInner>{
            self.0.lock().unwrap()
        }

        pub fn encrypt(&self, to_encrypt: &[u8]) -> GlobalResult<Vec<u8>> {
            let mut lock = self.get_inner();
            let nonce = lock.get_nonce();
            let mut final_vec = nonce.to_vec();
            final_vec.extend_from_slice(&lock.cipher.encrypt(&nonce, to_encrypt)?);
            Ok(final_vec)
        }

        pub fn decrypt(&self, to_decrypt: &[u8]) -> GlobalResult<Vec<u8>> {
            let nonce_counter = <NonceBytes>::try_from(to_decrypt.get(0..12).ok_or(GlobalError::RETURNED_NONE)?)?;
            let mut lock = self.get_inner();
            if (lock.nonce_counter < Self::MIDPOINT) == (nonce_counter < Self::MIDPOINT) { return Err(GlobalError::Const("invalid nonce")) }
            if lock.other_used_nonces.contains(&nonce_counter) {return Err(GlobalError::Const("reused nonce"))}
            let result = lock.cipher.decrypt(
                &Nonce::from(nonce_counter),
                to_decrypt.get(12..to_decrypt.len()).ok_or(GlobalError::RETURNED_NONE)?
            )?;
            //add nonce if successfully decrypted
            lock.other_used_nonces.insert(nonce_counter);
            Ok(result)
        }
    }
}