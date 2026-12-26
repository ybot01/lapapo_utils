use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sha3::{Digest, Sha3_256};

pub mod global_error;
pub mod base64;
pub mod random;
pub mod ip;
pub mod encryption;
pub mod vec_wrapper;

pub use x25519_dalek;
pub use ed25519_dalek;

pub type Sha3_256Hash = [u8;32];

pub fn get_sha3_256_hash(bytes: &[u8]) -> Sha3_256Hash{
    *Sha3_256::digest(bytes).as_array().unwrap()
}

pub fn timestamp() -> u64 {
    u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_millis()).unwrap_or_default()
}

pub fn concat_slices(arrays: &[&[u8]]) -> Vec<u8>{
    let mut to_return = Vec::new();
    arrays.iter().for_each(|x| to_return.extend_from_slice(x));
    to_return
}

pub struct ConcurrentQueue<T>(Mutex<VecDeque<T>>);

impl<T> ConcurrentQueue<T> {
    pub const fn new() -> Self {
        Self(Mutex::new(VecDeque::new()))
    }

    fn inner(&self) -> MutexGuard<'_, VecDeque<T>> {
        self.0.lock().unwrap()
    }

    pub fn push_back(&self, item: T){
        self.inner().push_back(item);
    }

    pub fn pop_front(&self) -> Option<T> {
        self.inner().pop_front()
    }

    pub fn len(&self) -> usize {
        self.inner().len()
    }

    pub fn clear(&self){
        self.inner().clear();
    }
}

pub fn print_info(message: &str) {
    println!(" | INFO | {}", message);
}

pub fn print_warn(message: &str) {
    eprintln!(" | WARN | {}", message);
}

pub fn print_error(message: &str) {
    eprintln!(" | ERROR | {}", message);
}

pub fn print_critical_error(message: &str) {
    eprintln!(" | CRITICAL ERROR | {}", message);
}