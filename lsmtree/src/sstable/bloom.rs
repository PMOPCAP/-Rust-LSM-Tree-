use crc32fast::Hasher;
use std::collections::HashMap;

pub struct BloomFilter {
    bits: Vec<bool>,
    num_bits: usize,
    num_hashes: usize,
}

impl BloomFilter {
    pub fn new(num_keys: usize, bits_per_key: usize) -> Self {
        let num_bits = num_keys * bits_per_key;
        let num_bits = (num_bits + 7) / 8 * 8;
        
        let num_hashes = (bits_per_key as f64 * 0.6931).ln() as usize;
        let num_hashes = num_hashes.max(1).min(30);

        Self {
            bits: vec![false; num_bits],
            num_bits,
            num_hashes,
        }
    }

    pub fn from_bits(bits: Vec<bool>, num_hashes: usize) -> Self {
        let num_bits = bits.len();
        Self {
            bits,
            num_bits,
            num_hashes,
        }
    }

    fn hash(&self, key: &[u8], seed: u32) -> usize {
        let mut hasher = Hasher::new_with_initial(seed);
        hasher.update(key);
        (hasher.finalize() as usize) % self.num_bits
    }

    pub fn add(&mut self, key: &[u8]) {
        for i in 0..self.num_hashes {
            let idx = self.hash(key, i as u32);
            self.bits[idx] = true;
        }
    }

    pub fn might_contain(&self, key: &[u8]) -> bool {
        for i in 0..self.num_hashes {
            let idx = self.hash(key, i as u32);
            if !self.bits[idx] {
                return false;
            }
        }
        true
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut data = Vec::new();
        
        data.extend_from_slice(&(self.num_bits as u32).to_le_bytes());
        data.extend_from_slice(&(self.num_hashes as u32).to_le_bytes());
        
        let num_bytes = (self.num_bits + 7) / 8;
        let mut bytes = vec![0u8; num_bytes];
        for (i, bit) in self.bits.iter().enumerate() {
            if *bit {
                bytes[i / 8] |= 1 << (i % 8);
            }
        }
        data.extend_from_slice(&bytes);
        
        data
    }

    pub fn deserialize(data: &[u8]) -> Option<Self> {
        if data.len() < 8 {
            return None;
        }
        
        let num_bits = u32::from_le_bytes(data[0..4].try_into().ok()?) as usize;
        let num_hashes = u32::from_le_bytes(data[4..8].try_into().ok()?) as usize;
        
        let num_bytes = (num_bits + 7) / 8;
        if data.len() < 8 + num_bytes {
            return None;
        }
        
        let mut bits = vec![false; num_bits];
        for i in 0..num_bits {
            let byte_idx = i / 8;
            let bit_idx = i % 8;
            bits[i] = (data[8 + byte_idx] & (1 << bit_idx)) != 0;
        }
        
        Some(Self {
            bits,
            num_bits,
            num_hashes,
        })
    }
}
