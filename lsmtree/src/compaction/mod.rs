use crate::memtable::types::Entry;
use crate::sstable::{SstableMeta, SstableReader, SstableWriter};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

pub struct CompactionManager {
    data_dir: PathBuf,
    levels: Vec<Vec<SstableMeta>>,
    max_levels: usize,
    file_number: u64,
    level0_capacity: usize,
    level_max_size: u64,
}

impl CompactionManager {
    pub fn new(data_dir: PathBuf, max_levels: usize, level_max_size: u64) -> Self {
        let mut manager = Self {
            data_dir: data_dir.clone(),
            levels: Vec::new(),
            max_levels,
            file_number: 0,
            level0_capacity: 4,
            level_max_size,
        };
        
        for _ in 0..max_levels {
            manager.levels.push(Vec::new());
        }
        
        if let Ok(entries) = fs::read_dir(&data_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map_or(false, |e| e == "sst") {
                    if let Ok(reader) = SstableReader::new(path.clone()) {
                        let meta = reader.meta().clone();
                        let level = meta.level;
                        let fnum = meta.file_number;
                        if level < manager.levels.len() {
                            manager.levels[level].push(meta);
                            if fnum >= manager.file_number {
                                manager.file_number = fnum + 1;
                            }
                        }
                    }
                }
            }
        }
        
        for level in &mut manager.levels {
            level.sort_by_key(|m| m.file_number);
        }
        
        manager
    }

    pub fn next_file_number(&mut self) -> u64 {
        let num = self.file_number;
        self.file_number += 1;
        num
    }

    pub fn get_sstable_path(&self, file_number: u64) -> PathBuf {
        self.data_dir.join(format!("{:010}.sst", file_number))
    }

    pub fn minor_compaction(&mut self, memtable_entries: Vec<Entry>) -> Option<SstableMeta> {
        if memtable_entries.is_empty() {
            return None;
        }

        let file_number = self.next_file_number();
        let path = self.get_sstable_path(file_number);

        let mut writer = SstableWriter::new(path, file_number, memtable_entries.len());
        for entry in &memtable_entries {
            writer.add_entry(entry.clone());
        }

        let meta = writer.finish().ok()?;
        
        self.levels[0].push(meta.clone());
        
        if self.levels[0].len() > self.level0_capacity {
            if let Some(compacted) = self.major_compaction(0) {
                return Some(compacted);
            }
        }
        
        Some(meta)
    }

    pub fn major_compaction(&mut self, level: usize) -> Option<SstableMeta> {
        if level >= self.levels.len() - 1 {
            return None;
        }

        let source_files: Vec<_> = self.levels[level].clone();
        if source_files.is_empty() {
            return None;
        }

        let mut all_entries: Vec<Entry> = Vec::new();
        
        for meta in &source_files {
            let path = self.get_sstable_path(meta.file_number);
            if let Ok(mut reader) = SstableReader::new(path) {
                for entry in reader.iter() {
                    all_entries.push(entry);
                }
            }
        }

        if all_entries.is_empty() {
            return None;
        }

        all_entries.sort_by(|a, b| {
            a.key.cmp(&b.key).then_with(|| a.sequence.cmp(&b.sequence))
        });

        let mut deduped: Vec<Entry> = Vec::new();
        let mut last_key: Option<Vec<u8>> = None;
        for entry in all_entries {
            if let Some(ref last) = last_key {
                if last == &entry.key {
                    continue;
                }
            }
            last_key = Some(entry.key.clone());
            deduped.push(entry);
        }

        let file_number = self.next_file_number();
        let path = self.get_sstable_path(file_number);

        let mut writer = SstableWriter::new(path, file_number, deduped.len());
        for entry in &deduped {
            writer.add_entry(entry.clone());
        }

        let new_meta = writer.finish().ok()?;

        for meta in source_files.iter() {
            let path = self.get_sstable_path(meta.file_number);
            let _ = fs::remove_file(path);
        }
        self.levels[level].clear();

        self.levels[level + 1].push(new_meta.clone());
        
        Some(new_meta)
    }

    pub fn get_level_files(&self, level: usize) -> &[SstableMeta] {
        if level < self.levels.len() {
            &self.levels[level]
        } else {
            &[]
        }
    }

    pub fn find_sstables_for_key(&self, key: &[u8]) -> Vec<(usize, SstableMeta)> {
        let mut result = Vec::new();
        
        for (level, files) in self.levels.iter().enumerate() {
            for meta in files {
                if key >= &meta.min_key && key <= &meta.max_key {
                    result.push((level, meta.clone()));
                }
            }
        }
        
        result
    }

    pub fn get(&self, key: &[u8]) -> Option<Entry> {
        let ssts = self.find_sstables_for_key(key);
        
        for (level, meta) in ssts.iter().rev() {
            let path = self.get_sstable_path(meta.file_number);
            if let Ok(mut reader) = SstableReader::new(path) {
                if reader.might_contain(key) {
                    if let Some(entry) = reader.get(key) {
                        if entry.value_type == crate::memtable::types::ValueType::Normal {
                            return Some(entry);
                        }
                    }
                }
            }
        }
        
        None
    }
}
