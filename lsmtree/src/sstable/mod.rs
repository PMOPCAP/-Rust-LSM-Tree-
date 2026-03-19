pub mod bloom;

use crate::memtable::types::Entry;
use crate::sstable::bloom::BloomFilter;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

const SSTABLE_MAGIC: u64 = 0x535354424C4F434B;

#[derive(Debug, Clone)]
pub struct SstableMeta {
    pub file_number: u64,
    pub level: usize,
    pub min_key: Vec<u8>,
    pub max_key: Vec<u8>,
    pub offset: u64,
    pub size: u64,
    pub bloom_offset: u64,
    pub bloom_size: u64,
    pub index_offset: u64,
    pub index_size: u64,
    pub entry_count: u64,
}

impl SstableMeta {
    pub fn serialize(&self) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&self.file_number.to_le_bytes());
        data.extend_from_slice(&(self.level as u32).to_le_bytes());
        data.extend_from_slice(&(self.min_key.len() as u32).to_le_bytes());
        data.extend_from_slice(&self.min_key);
        data.extend_from_slice(&(self.max_key.len() as u32).to_le_bytes());
        data.extend_from_slice(&self.max_key);
        data.extend_from_slice(&self.offset.to_le_bytes());
        data.extend_from_slice(&self.size.to_le_bytes());
        data.extend_from_slice(&self.bloom_offset.to_le_bytes());
        data.extend_from_slice(&self.bloom_size.to_le_bytes());
        data.extend_from_slice(&self.index_offset.to_le_bytes());
        data.extend_from_slice(&self.index_size.to_le_bytes());
        data.extend_from_slice(&self.entry_count.to_le_bytes());
        data
    }

    pub fn deserialize(data: &[u8]) -> Option<Self> {
        let mut offset = 0;
        let file_number = u64::from_le_bytes(data[offset..offset + 8].try_into().ok()?);
        offset += 8;
        let level = u32::from_le_bytes(data[offset..offset + 4].try_into().ok()?) as usize;
        offset += 4;
        let min_key_len = u32::from_le_bytes(data[offset..offset + 4].try_into().ok()?) as usize;
        offset += 4;
        let min_key = data[offset..offset + min_key_len].to_vec();
        offset += min_key_len;
        let max_key_len = u32::from_le_bytes(data[offset..offset + 4].try_into().ok()?) as usize;
        offset += 4;
        let max_key = data[offset..offset + max_key_len].to_vec();
        offset += max_key_len;
        let offset_val = u64::from_le_bytes(data[offset..offset + 8].try_into().ok()?);
        offset += 8;
        let size = u64::from_le_bytes(data[offset..offset + 8].try_into().ok()?);
        offset += 8;
        let bloom_offset = u64::from_le_bytes(data[offset..offset + 8].try_into().ok()?);
        offset += 8;
        let bloom_size = u64::from_le_bytes(data[offset..offset + 8].try_into().ok()?);
        offset += 8;
        let index_offset = u64::from_le_bytes(data[offset..offset + 8].try_into().ok()?);
        offset += 8;
        let index_size = u64::from_le_bytes(data[offset..offset + 8].try_into().ok()?);
        offset += 8;
        let entry_count = u64::from_le_bytes(data[offset..offset + 8].try_into().ok()?);
        Some(Self { file_number, level, min_key, max_key, offset: offset_val, size, bloom_offset, bloom_size, index_offset, index_size, entry_count })
    }
}

pub struct SstableWriter {
    writer: BufWriter<File>,
    file_number: u64,
    entries: Vec<Entry>,
    index: HashMap<Vec<u8>, u64>,
    bloom: BloomFilter,
    current_offset: u64,
}

impl SstableWriter {
    pub fn new(path: PathBuf, file_number: u64, expected_entries: usize) -> Self {
        let file = OpenOptions::new().create(true).write(true).open(&path)
            .expect("Failed to create SSTable file");
        Self {
            writer: BufWriter::new(file),
            file_number,
            entries: Vec::with_capacity(expected_entries),
            index: HashMap::new(),
            bloom: BloomFilter::new(expected_entries.max(1), 10),
            current_offset: 0,
        }
    }

    pub fn add_entry(&mut self, entry: Entry) {
        if !self.entries.is_empty() && entry.key < self.entries.last().unwrap().key {
            panic!("Entries must be sorted");
        }
        self.bloom.add(&entry.key);
        self.entries.push(entry);
    }

    pub fn finish(mut self) -> std::io::Result<SstableMeta> {
        let min_key = self.entries.first().map(|e| e.key.clone()).unwrap_or_default();
        let max_key = self.entries.last().map(|e| e.key.clone()).unwrap_or_default();
        let entry_count = self.entries.len() as u64;
        let data_offset = self.current_offset;
        
        for entry in &self.entries {
            self.writer.write_all(&(entry.key.len() as u32).to_le_bytes())?;
            self.writer.write_all(&entry.key)?;
            self.writer.write_all(&(entry.value.len() as u32).to_le_bytes())?;
            self.writer.write_all(&entry.value)?;
            self.writer.write_all(&entry.sequence.to_le_bytes())?;
            self.writer.write_all(&[entry.value_type as u8])?;
            self.index.insert(entry.key.clone(), self.current_offset);
            self.current_offset += 4 + entry.key.len() as u64 + 4 + entry.value.len() as u64 + 8 + 1;
        }

        let index_offset = self.current_offset;
        for (key, &offset) in &self.index {
            self.writer.write_all(&(key.len() as u32).to_le_bytes())?;
            self.writer.write_all(key)?;
            self.writer.write_all(&offset.to_le_bytes())?;
        }

        let bloom_offset = self.current_offset;
        let bloom_data = self.bloom.serialize();
        self.writer.write_all(&bloom_data)?;

        let meta = SstableMeta {
            file_number: self.file_number,
            level: 0,
            min_key,
            max_key,
            offset: data_offset,
            size: index_offset - data_offset,
            bloom_offset,
            bloom_size: bloom_data.len() as u64,
            index_offset,
            index_size: bloom_offset - index_offset,
            entry_count,
        };

        let meta_data = meta.serialize();
        self.writer.write_all(&meta_data)?;
        self.writer.write_all(&SSTABLE_MAGIC.to_le_bytes())?;
        self.writer.flush()?;
        
        Ok(meta)
    }
}

pub struct SstableReader {
    reader: BufReader<File>,
    meta: SstableMeta,
    bloom: BloomFilter,
    index: HashMap<Vec<u8>, u64>,
}

impl SstableReader {
    pub fn new(path: PathBuf) -> std::io::Result<Self> {
        let file = OpenOptions::new().read(true).open(&path)?;
        let file_size = file.metadata()?.len();
        let mut reader = BufReader::new(file);

        reader.seek(SeekFrom::End(-8))?;
        let mut magic_buf = [0u8; 8];
        reader.read_exact(&mut magic_buf)?;
        if u64::from_le_bytes(magic_buf) != SSTABLE_MAGIC {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid SSTable"));
        }

        let meta_size = 8 + 4 + 4 + 4 + 256 + 4 + 256 + 8 * 6;
        reader.seek(SeekFrom::End(-(8 + meta_size as i64)))?;
        let mut meta_bytes = vec![0u8; meta_size as usize];
        reader.read_exact(&mut meta_bytes)?;
        let meta = SstableMeta::deserialize(&meta_bytes).ok_or_else(|| 
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Failed to parse meta"))?;

        reader.seek(SeekFrom::Start(meta.index_offset))?;
        let mut index = HashMap::new();
        let mut pos = meta.index_offset;
        while pos < meta.bloom_offset {
            let mut key_len_buf = [0u8; 4];
            reader.read_exact(&mut key_len_buf)?;
            let key_len = u32::from_le_bytes(key_len_buf) as usize;
            let mut key = vec![0u8; key_len];
            reader.read_exact(&mut key)?;
            let mut offset_buf = [0u8; 8];
            reader.read_exact(&mut offset_buf)?;
            let offset = u64::from_le_bytes(offset_buf);
            index.insert(key, offset);
            pos += 4 + key_len as u64 + 8;
        }

        let bloom_size = meta.bloom_size as usize;
        let bloom_offset = file_size - 8 - meta_size as u64 - bloom_size as u64;
        reader.seek(SeekFrom::Start(bloom_offset))?;
        let mut bloom_data = vec![0u8; bloom_size];
        reader.read_exact(&mut bloom_data)?;
        let bloom = BloomFilter::deserialize(&bloom_data).ok_or_else(|| 
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Failed to parse bloom"))?;

        Ok(Self { reader, meta, bloom, index })
    }

    pub fn might_contain(&self, key: &[u8]) -> bool {
        self.bloom.might_contain(key)
    }

    pub fn get(&mut self, key: &[u8]) -> Option<Entry> {
        if !self.might_contain(key) {
            return None;
        }
        let offset = *self.index.get(key)?;
        if offset < self.meta.offset || offset >= self.meta.index_offset {
            return None;
        }
        self.reader.seek(SeekFrom::Start(offset)).ok()?;
        
        let mut key_len_buf = [0u8; 4];
        self.reader.read_exact(&mut key_len_buf).ok()?;
        let key_len = u32::from_le_bytes(key_len_buf) as usize;
        let mut read_key = vec![0u8; key_len];
        self.reader.read_exact(&mut read_key).ok()?;
        if &read_key != key { return None; }

        let mut value_len_buf = [0u8; 4];
        self.reader.read_exact(&mut value_len_buf).ok()?;
        let value_len = u32::from_le_bytes(value_len_buf) as usize;
        let mut value = vec![0u8; value_len];
        self.reader.read_exact(&mut value).ok()?;

        let mut seq_buf = [0u8; 8];
        self.reader.read_exact(&mut seq_buf).ok()?;
        let sequence = u64::from_le_bytes(seq_buf);
        
        let mut type_buf = [0u8; 1];
        self.reader.read_exact(&mut type_buf).ok()?;
        let value_type = if type_buf[0] == 0 {
            crate::memtable::types::ValueType::Normal
        } else {
            crate::memtable::types::ValueType::Tombstone
        };

        Some(Entry { key: read_key, value, value_type, sequence })
    }

    pub fn meta(&self) -> &SstableMeta {
        &self.meta
    }

    pub fn iter(&mut self) -> SstableIterator {
        let offset = self.meta.offset;
        let index_offset = self.meta.index_offset;
        SstableIterator {
            reader: self,
            current_offset: offset,
            index_offset,
            exhausted: false,
        }
    }
}

pub struct SstableIterator<'a> {
    reader: &'a mut SstableReader,
    current_offset: u64,
    index_offset: u64,
    exhausted: bool,
}

impl<'a> Iterator for SstableIterator<'a> {
    type Item = Entry;

    fn next(&mut self) -> Option<Self::Item> {
        if self.exhausted || self.current_offset >= self.index_offset {
            self.exhausted = true;
            return None;
        }
        self.reader.reader.seek(SeekFrom::Start(self.current_offset)).ok()?;

        let mut key_len_buf = [0u8; 4];
        self.reader.reader.read_exact(&mut key_len_buf).ok()?;
        let key_len = u32::from_le_bytes(key_len_buf) as usize;
        let mut key = vec![0u8; key_len];
        self.reader.reader.read_exact(&mut key).ok()?;
        
        let mut value_len_buf = [0u8; 4];
        self.reader.reader.read_exact(&mut value_len_buf).ok()?;
        let value_len = u32::from_le_bytes(value_len_buf) as usize;
        let mut value = vec![0u8; value_len];
        self.reader.reader.read_exact(&mut value).ok()?;

        let mut seq_buf = [0u8; 8];
        self.reader.reader.read_exact(&mut seq_buf).ok()?;
        let sequence = u64::from_le_bytes(seq_buf);
        
        let mut type_buf = [0u8; 1];
        self.reader.reader.read_exact(&mut type_buf).ok()?;
        let value_type = if type_buf[0] == 0 {
            crate::memtable::types::ValueType::Normal
        } else {
            crate::memtable::types::ValueType::Tombstone
        };

        self.current_offset += 4 + key_len as u64 + 4 + value_len as u64 + 8 + 1;
        Some(Entry { key, value, value_type, sequence })
    }
}
