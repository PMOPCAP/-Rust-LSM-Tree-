pub mod types;

pub use types::{Entry, ValueType};

mod skiplist;
pub use skiplist::{SkipList, SkipListIterator};

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

pub struct MemTable {
    skiplist: Arc<SkipList>,
    size: AtomicUsize,
    is_frozen: AtomicBool,
    max_size: usize,
}

impl MemTable {
    pub fn new(max_size: usize) -> Self {
        Self {
            skiplist: Arc::new(SkipList::new(16)),
            size: AtomicUsize::new(0),
            is_frozen: AtomicBool::new(false),
            max_size,
        }
    }

    pub fn set(&self, key: Vec<u8>, value: Vec<u8>) -> Option<Entry> {
        if self.is_frozen.load(Ordering::Acquire) {
            return None;
        }

        let entry_size = key.len() + value.len();

        let result = self.skiplist.insert(key, value);

        if result.is_none() {
            self.size.fetch_add(entry_size, Ordering::Release);
        }

        if self.size.load(Ordering::Acquire) >= self.max_size {
            self.is_frozen.store(true, Ordering::Release);
        }

        result
    }

    pub fn get(&self, key: &[u8]) -> Option<Entry> {
        self.skiplist.get(key)
    }

    pub fn delete(&self, key: &[u8]) -> Option<Entry> {
        self.skiplist.delete(key)
    }

    pub fn is_full(&self) -> bool {
        self.size.load(Ordering::Acquire) >= self.max_size
    }

    pub fn is_frozen(&self) -> bool {
        self.is_frozen.load(Ordering::Acquire)
    }

    pub fn freeze(&self) {
        self.is_frozen.store(true, Ordering::Release);
    }

    pub fn unfreeze(&self) {
        self.is_frozen.store(false, Ordering::Release);
    }

    pub fn iter(&self) -> SkipListIterator {
        self.skiplist.iter()
    }

    pub fn len(&self) -> usize {
        self.skiplist.len()
    }

    pub fn is_empty(&self) -> bool {
        self.skiplist.is_empty()
    }

    pub fn get_all_entries(&self) -> Vec<Entry> {
        self.skiplist.get_all_entries()
    }

    pub fn size(&self) -> usize {
        self.size.load(Ordering::Acquire)
    }
}

impl Clone for MemTable {
    fn clone(&self) -> Self {
        Self {
            skiplist: Arc::clone(&self.skiplist),
            size: AtomicUsize::new(self.size.load(Ordering::Acquire)),
            is_frozen: AtomicBool::new(self.is_frozen.load(Ordering::Acquire)),
            max_size: self.max_size,
        }
    }
}
