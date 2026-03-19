#[cfg(test)]
mod tests {
    use super::*;
    use crate::memtable::SkipList;
    use crate::sstable::bloom::BloomFilter;

    #[test]
    fn test_skiplist_insert_and_get() {
        let list = SkipList::new(16);
        
        list.insert(b"key1".to_vec(), b"value1".to_vec());
        list.insert(b"key2".to_vec(), b"value2".to_vec());
        
        let result = list.get(b"key1");
        assert!(result.is_some());
        assert_eq!(result.unwrap().value, b"value1");
        
        let result = list.get(b"key2");
        assert!(result.is_some());
        assert_eq!(result.unwrap().value, b"value2");
        
        let result = list.get(b"key3");
        assert!(result.is_none());
    }

    #[test]
    fn test_skiplist_delete() {
        let list = SkipList::new(16);
        
        list.insert(b"key1".to_vec(), b"value1".to_vec());
        list.delete(b"key1");
        
        let result = list.get(b"key1");
        assert!(result.is_none());
    }

    #[test]
    fn test_skiplist_iter() {
        let list = SkipList::new(16);
        
        list.insert(b"key1".to_vec(), b"value1".to_vec());
        list.insert(b"key2".to_vec(), b"value2".to_vec());
        list.insert(b"key3".to_vec(), b"value3".to_vec());
        
        let entries: Vec<_> = list.iter().collect();
        assert_eq!(entries.len(), 3);
    }

    #[test]
    fn test_bloom_filter() {
        let mut filter = BloomFilter::new(100, 10);
        
        filter.add(b"key1");
        filter.add(b"key2");
        filter.add(b"key3");
        
        assert!(filter.might_contain(b"key1"));
        assert!(filter.might_contain(b"key2"));
        assert!(filter.might_contain(b"key3"));
        assert!(!filter.might_contain(b"key_not_exist"));
    }

    #[test]
    fn test_bloom_filter_serialize() {
        let mut filter = BloomFilter::new(100, 10);
        filter.add(b"key1");
        
        let data = filter.serialize();
        let restored = BloomFilter::deserialize(&data);
        
        assert!(restored.is_some());
        assert!(restored.unwrap().might_contain(b"key1"));
    }

    #[test]
    fn test_lsm_tree_basic() {
        use crate::{Config, LsmTree};
        
        let config = Config {
            data_dir: std::path::PathBuf::from("test_data"),
            memtable_size_limit: 1024 * 1024,
            sstable_max_size: 4 * 1024 * 1024,
            num_levels: 4,
            bloom_filter_bits_per_key: 10,
        };
        
        let _ = std::fs::remove_dir_all(&config.data_dir);
        
        let tree = LsmTree::new(config.clone()).expect("Failed to create tree");
        
        tree.set("key1".to_string(), "value1".to_string()).unwrap();
        tree.set("key2".to_string(), "value2".to_string()).unwrap();
        
        let result = tree.get("key1");
        assert_eq!(result, Some("value1".to_string()));
        
        let result = tree.get("key2");
        assert_eq!(result, Some("value2".to_string()));
        
        let result = tree.get("key3");
        assert_eq!(result, None);
        
        let _ = std::fs::remove_dir_all(&config.data_dir);
    }

    #[test]
    fn test_lsm_tree_delete() {
        use crate::{Config, LsmTree};
        
        let config = Config {
            data_dir: std::path::PathBuf::from("test_data_delete"),
            memtable_size_limit: 1024 * 1024,
            sstable_max_size: 4 * 1024 * 1024,
            num_levels: 4,
            bloom_filter_bits_per_key: 10,
        };
        
        let _ = std::fs::remove_dir_all(&config.data_dir);
        
        let tree = LsmTree::new(config.clone()).expect("Failed to create tree");
        
        tree.set("key1".to_string(), "value1".to_string()).unwrap();
        tree.delete("key1".to_string()).unwrap();
        
        let result = tree.get("key1");
        assert_eq!(result, None);
        
        let _ = std::fs::remove_dir_all(&config.data_dir);
    }

    #[test]
    fn test_lsm_tree_scan() {
        use crate::{Config, LsmTree};
        
        let config = Config {
            data_dir: std::path::PathBuf::from("test_data_scan"),
            memtable_size_limit: 1024 * 1024,
            sstable_max_size: 4 * 1024 * 1024,
            num_levels: 4,
            bloom_filter_bits_per_key: 10,
        };
        
        let _ = std::fs::remove_dir_all(&config.data_dir);
        
        let tree = LsmTree::new(config.clone()).expect("Failed to create tree");
        
        tree.set("apple".to_string(), "1".to_string()).unwrap();
        tree.set("banana".to_string(), "2".to_string()).unwrap();
        tree.set("cherry".to_string(), "3".to_string()).unwrap();
        
        let results = tree.scan();
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].0, "apple");
        assert_eq!(results[1].0, "banana");
        assert_eq!(results[2].0, "cherry");
        
        let _ = std::fs::remove_dir_all(&config.data_dir);
    }
}
