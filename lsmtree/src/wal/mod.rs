use crate::memtable::types::Entry;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

const WAL_MAGIC: u32 = 0x4C534D54;
const WAL_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WalOp {
    Put = 1,
    Delete = 2,
}

pub struct WalWriter {
    writer: BufWriter<File>,
    path: PathBuf,
    position: u64,
}

impl WalWriter {
    pub fn new(path: PathBuf) -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;
        
        let mut writer = BufWriter::new(file);
        let position = writer.seek(SeekFrom::End(0))?;

        Ok(Self {
            writer,
            path,
            position,
        })
    }

    pub fn write_entry(&mut self, entry: &Entry) -> std::io::Result<u64> {
        let pos = self.position;
        
        self.writer.write_all(&WAL_MAGIC.to_le_bytes())?;
        self.writer.write_all(&WAL_VERSION.to_le_bytes())?;
        
        let is_delete = entry.value_type == crate::memtable::types::ValueType::Tombstone;
        let op = if is_delete { WalOp::Delete } else { WalOp::Put };
        let op_byte = op as u8;
        self.writer.write_all(&[op_byte])?;
        
        let seq = entry.sequence;
        self.writer.write_all(&seq.to_le_bytes())?;
        
        let key_len = entry.key.len() as u32;
        self.writer.write_all(&key_len.to_le_bytes())?;
        self.writer.write_all(&entry.key)?;
        
        if !is_delete {
            let value_len = entry.value.len() as u32;
            self.writer.write_all(&value_len.to_le_bytes())?;
            self.writer.write_all(&entry.value)?;
        }
        
        self.writer.flush()?;
        
        let record_size = 4 + 4 + 1 + 8 + 4 + entry.key.len() 
            + if !is_delete { 4 + entry.value.len() } else { 0 };
        self.position += record_size as u64;
        
        Ok(pos)
    }

    pub fn sync(&mut self) -> std::io::Result<()> {
        self.writer.flush()?;
        self.writer.get_ref().sync_all()?;
        Ok(())
    }

    pub fn close(&mut self) -> std::io::Result<()> {
        self.sync()?;
        self.writer = BufWriter::new(File::create(self.path.clone())?);
        self.position = 0;
        Ok(())
    }
}

pub struct WalReader {
    reader: BufReader<File>,
    path: PathBuf,
}

impl WalReader {
    pub fn new(path: PathBuf) -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .open(&path)?;
        
        Ok(Self {
            reader: BufReader::new(file),
            path,
        })
    }

    pub fn recover(&mut self) -> std::io::Result<Vec<Entry>> {
        let mut entries = Vec::new();
        self.reader.seek(SeekFrom::Start(0))?;

        loop {
            let mut magic_buf = [0u8; 4];
            match self.reader.read_exact(&mut magic_buf) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e),
            }

            let magic = u32::from_le_bytes(magic_buf);
            if magic != WAL_MAGIC {
                break;
            }

            let mut version_buf = [0u8; 4];
            self.reader.read_exact(&mut version_buf)?;
            let _version = u32::from_le_bytes(version_buf);

            let mut op_buf = [0u8; 1];
            self.reader.read_exact(&mut op_buf)?;
            let op = op_buf[0];

            let mut seq_buf = [0u8; 8];
            self.reader.read_exact(&mut seq_buf)?;
            let sequence = u64::from_le_bytes(seq_buf);

            let mut key_len_buf = [0u8; 4];
            self.reader.read_exact(&mut key_len_buf)?;
            let key_len = u32::from_le_bytes(key_len_buf) as usize;

            let mut key = vec![0u8; key_len];
            self.reader.read_exact(&mut key)?;

            let entry = if op == WalOp::Put as u8 {
                let mut value_len_buf = [0u8; 4];
                self.reader.read_exact(&mut value_len_buf)?;
                let value_len = u32::from_le_bytes(value_len_buf) as usize;

                let mut value = vec![0u8; value_len];
                self.reader.read_exact(&mut value)?;
                Entry::new(key, value, sequence)
            } else {
                Entry::tombstone(key, sequence)
            };

            entries.push(entry);
        }

        Ok(entries)
    }
}

pub struct Wal {
    writer: Option<WalWriter>,
    reader: Option<WalReader>,
    path: PathBuf,
}

impl Wal {
    pub fn new(data_dir: &PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(data_dir)?;
        let path = data_dir.join("wal.log");
        
        Ok(Self {
            writer: Some(WalWriter::new(path.clone())?),
            reader: Some(WalReader::new(path.clone())?),
            path,
        })
    }

    pub fn write(&mut self, entry: &Entry) -> std::io::Result<u64> {
        if let Some(ref mut writer) = self.writer {
            writer.write_entry(entry)
        } else {
            Ok(0)
        }
    }

    pub fn sync(&mut self) -> std::io::Result<()> {
        if let Some(ref mut writer) = self.writer {
            writer.sync()
        } else {
            Ok(())
        }
    }

    pub fn recover(&mut self) -> std::io::Result<Vec<Entry>> {
        if let Some(ref mut reader) = self.reader {
            reader.recover()
        } else {
            Ok(Vec::new())
        }
    }

    pub fn rotate(&mut self) -> std::io::Result<()> {
        self.writer = Some(WalWriter::new(self.path.clone())?);
        self.reader = Some(WalReader::new(self.path.clone())?);
        Ok(())
    }
}
