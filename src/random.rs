use std::cell::RefCell;
use rand::rngs::ChaCha20Rng;
use rand::{Rng, SeedableRng};

thread_local! {
    static THREAD_RNG: RefCell<ChaCha20Rng> = RefCell::new(ChaCha20Rng::from_seed(rand::random()));
}

pub fn get_random_bytes<const N: usize>() -> [u8;N]{
    let mut bytes = [0; N];
    THREAD_RNG.with_borrow_mut(|x| x.fill_bytes(&mut bytes));
    bytes
}

pub fn get_random_vec_u8(length: usize) -> Vec<u8> {
    let mut bytes = vec![0; length];
    THREAD_RNG.with_borrow_mut(|x| x.fill_bytes(&mut bytes));
    bytes
}