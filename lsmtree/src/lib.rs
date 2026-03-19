pub mod memtable;
pub mod wal;
pub mod sstable;
pub mod compaction;
pub mod engine;

pub use engine::LsmTree;

use std::path::PathBuf;

#[derive(Clone)]
pub struct Config {
    pub data_dir: PathBuf,
    pub memtable_size_limit: usize,
    pub sstable_max_size: usize,
    pub num_levels: usize,
    pub bloom_filter_bits_per_key: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            data_dir: PathBuf::from("data"),
            memtable_size_limit: 64 * 1024 * 1024,
            sstable_max_size: 4 * 1024 * 1024,
            num_levels: 4,
            bloom_filter_bits_per_key: 10,
        }
    }
}
