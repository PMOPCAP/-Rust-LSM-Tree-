#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValueType {
    Normal,
    Tombstone,
}

#[derive(Clone)]
pub struct Entry {
    pub key: Vec<u8>,
    pub value: Vec<u8>,
    pub value_type: ValueType,
    pub sequence: u64,
}

impl Entry {
    pub fn new(key: Vec<u8>, value: Vec<u8>, sequence: u64) -> Self {
        Self {
            key,
            value,
            value_type: ValueType::Normal,
            sequence,
        }
    }

    pub fn tombstone(key: Vec<u8>, sequence: u64) -> Self {
        Self {
            key,
            value: Vec::new(),
            value_type: ValueType::Tombstone,
            sequence,
        }
    }

    pub fn key_str(&self) -> String {
        String::from_utf8_lossy(&self.key).to_string()
    }

    pub fn value_str(&self) -> String {
        String::from_utf8_lossy(&self.value).to_string()
    }
}

impl std::fmt::Debug for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Entry(key: {}, seq: {}, type: {:?})",
            self.key_str(),
            self.sequence,
            self.value_type
        )
    }
}
