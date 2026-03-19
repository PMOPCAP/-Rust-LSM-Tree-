use crate::compaction::CompactionManager;
use crate::memtable::{MemTable, ValueType};
use crate::memtable::types::Entry;
use crate::wal::Wal;
use crate::Config;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

pub struct LsmTree {
    memtable: Arc<MemTable>,
    immutables: RwLock<Vec<Arc<MemTable>>>,
    compaction: RwLock<CompactionManager>,
    wal: RwLock<Wal>,
    config: Config,
    sstables: RwLock<HashMap<u64, PathBuf>>,
}

impl LsmTree {
    pub fn new(config: Config) -> std::io::Result<Self> {
        let data_dir = config.data_dir.clone();
        fs::create_dir_all(&data_dir)?;

        let wal = Wal::new(&data_dir)?;

        let compaction = CompactionManager::new(
            data_dir.clone(),
            config.num_levels,
            config.sstable_max_size as u64,
        );

        let mut tree = Self {
            memtable: Arc::new(MemTable::new(config.memtable_size_limit)),
            immutables: RwLock::new(Vec::new()),
            compaction: RwLock::new(compaction),
            wal: RwLock::new(wal),
            config: config.clone(),
            sstables: RwLock::new(HashMap::new()),
        };

        tree.recover()?;

        Ok(tree)
    }

    fn recover(&mut self) -> std::io::Result<()> {
        let mut wal = self.wal.write();
        let entries = wal.recover()?;

        for entry in entries {
            let _ = self.memtable.set(entry.key, entry.value);
        }

        Ok(())
    }

    pub fn set(&mut self, key: String, value: String) -> std::io::Result<()> {
        let key_bytes = key.as_bytes().to_vec();
        let value_bytes = value.as_bytes().to_vec();

        {
            let mut wal = self.wal.write();
            let entry = Entry::new(key_bytes.clone(), value_bytes.clone(), 0);
            wal.write(&entry)?;
            wal.sync()?;
        }

        if self.memtable.set(key_bytes.clone(), value_bytes).is_none() {
            if self.memtable.is_frozen() {
                let frozen = Arc::clone(&self.memtable);
                {
                    let mut immutables = self.immutables.write();
                    immutables.push(frozen);
                }

                self.memtable = Arc::new(MemTable::new(self.config.memtable_size_limit));
            }
        }

        if self.memtable.is_full() {
            self.trigger_compaction()?;
        }

        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let key_bytes = key.as_bytes();

        if let Some(entry) = self.memtable.get(key_bytes) {
            if entry.value_type == ValueType::Normal {
                return Some(entry.value_str());
            }
            return None;
        }

        {
            let immutables = self.immutables.read();
            for mem in immutables.iter().rev() {
                if let Some(entry) = mem.get(key_bytes) {
                    if entry.value_type == ValueType::Normal {
                        return Some(entry.value_str());
                    }
                    return None;
                }
            }
        }

        {
            let compaction = self.compaction.read();
            if let Some(entry) = compaction.get(key_bytes) {
                return Some(entry.value_str());
            }
        }

        None
    }

    pub fn delete(&mut self, key: &str) -> std::io::Result<()> {
        let key_bytes = key.as_bytes().to_vec();

        {
            let mut wal = self.wal.write();
            let entry = Entry::tombstone(key_bytes.clone(), 0);
            wal.write(&entry)?;
            wal.sync()?;
        }

        self.memtable.delete(&key_bytes);

        if self.memtable.is_full() {
            self.trigger_compaction()?;
        }

        Ok(())
    }

    fn trigger_compaction(&mut self) -> std::io::Result<()> {
        {
            let memtable = Arc::clone(&self.memtable);
            self.memtable.freeze();

            if self.memtable.is_empty() {
                self.memtable.unfreeze();
                return Ok(());
            }

            let entries = memtable.get_all_entries();

            let mut compaction = self.compaction.write();
            if let Some(meta) = compaction.minor_compaction(entries) {
                let mut sstables = self.sstables.write();
                sstables.insert(meta.file_number, compaction.get_sstable_path(meta.file_number));
            }
        }

        {
            let frozen = Arc::clone(&self.memtable);
            self.memtable = Arc::new(MemTable::new(self.config.memtable_size_limit));
            self.memtable.unfreeze();

            let mut immutables = self.immutables.write();
            immutables.push(frozen);
        }

        Ok(())
    }

    pub fn scan(&self) -> Vec<(String, String)> {
        let mut results: HashMap<Vec<u8>, (u64, Vec<u8>)> = HashMap::new();

        let mem_entries = self.memtable.get_all_entries();
        for entry in mem_entries {
            if entry.value_type == ValueType::Normal {
                results.insert(entry.key, (entry.sequence, entry.value));
            } else {
                results.remove(&entry.key);
            }
        }

        {
            let immutables = self.immutables.read();
            for mem in immutables.iter() {
                let entries = mem.get_all_entries();
                for entry in entries {
                    if entry.value_type == ValueType::Normal {
                        results.insert(entry.key.clone(), (entry.sequence, entry.value));
                    } else {
                        results.remove(&entry.key);
                    }
                }
            }
        }

        let mut sorted: Vec<(Vec<u8>, (u64, Vec<u8>))> = results.into_iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));

        sorted
            .into_iter()
            .map(|(k, (_, v))| (String::from_utf8_lossy(&k).to_string(), String::from_utf8_lossy(&v).to_string()))
            .collect()
    }

    pub fn len(&self) -> usize {
        let mut total = self.memtable.len();

        let immutables = self.immutables.read();
        for mem in immutables.iter() {
            total += mem.len();
        }

        total
    }
}
