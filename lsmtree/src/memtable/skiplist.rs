use crate::memtable::types::{Entry, ValueType};
use std::cell::RefCell;
use std::rc::Rc;
use std::fmt;

struct Node {
    entry: Entry,
    forward: Vec<Option<Rc<RefCell<Node>>>>,
}

impl Node {
    fn new(entry: Entry, level: usize) -> Self {
        let mut forward = Vec::with_capacity(level);
        for _ in 0..level {
            forward.push(None);
        }
        Self { entry, forward }
    }
}

pub struct SkipList {
    head: Rc<RefCell<Node>>,
    max_level: usize,
    probability: f64,
    length: Rc<RefCell<usize>>,
    sequence: Rc<RefCell<u64>>,
}

impl SkipList {
    pub fn new(max_level: usize) -> Self {
        let head = Rc::new(RefCell::new(Node::new_dummy(max_level)));
        Self {
            head,
            max_level,
            probability: 0.5,
            length: Rc::new(RefCell::new(0)),
            sequence: Rc::new(RefCell::new(0)),
        }
    }

    fn random_level(&self) -> usize {
        let mut level = 0;
        while level < self.max_level {
            if rand::random::<f64>() < self.probability {
                level += 1;
            } else {
                break;
            }
        }
        level.max(1)
    }

    pub fn insert(&self, key: Vec<u8>, value: Vec<u8>) -> Option<Entry> {
        let level = {
            let mut s = self.sequence.borrow_mut();
            *s += 1;
            *s
        };

        let mut update: Vec<Rc<RefCell<Node>>> = vec![Rc::clone(&self.head); self.max_level];
        
        let mut node: Rc<RefCell<Node>> = Rc::clone(&self.head);
        for i in (0..self.max_level).rev() {
            loop {
                let next = {
                    let n = node.borrow();
                    n.forward[i].as_ref().map(|n| Rc::clone(n))
                };
                match next {
                    Some(ref next_node) => {
                        let next_entry = next_node.borrow();
                        if next_entry.entry.key >= key {
                            break;
                        }
                        node = Rc::clone(next_node);
                    }
                    None => break,
                }
            }
            update[i] = Rc::clone(&node);
        }

        let new_level = self.random_level();
        let new_node = Rc::new(RefCell::new(Node::new(Entry::new(key, value, level), new_level)));
        
        for i in 0..new_level {
            if i < update.len() {
                let next = {
                    let n = update[i].borrow();
                    n.forward[i].clone()
                };
                new_node.borrow_mut().forward[i] = next;
                update[i].borrow_mut().forward[i] = Some(Rc::clone(&new_node));
            }
        }

        *self.length.borrow_mut() += 1;

        None
    }

    pub fn get(&self, key: &[u8]) -> Option<Entry> {
        let node: Rc<RefCell<Node>> = Rc::clone(&self.head);

        for i in (0..self.max_level).rev() {
            let mut current: Rc<RefCell<Node>> = Rc::clone(&node);
            loop {
                let next = {
                    let n = current.borrow();
                    n.forward[i].as_ref().map(|n| Rc::clone(n))
                };
                match next {
                    Some(ref next_node) => {
                        let next_entry = next_node.borrow();
                        if next_entry.entry.key > key.to_vec() {
                            break;
                        }
                        if next_entry.entry.key == key.to_vec() {
                            if next_entry.entry.value_type == ValueType::Tombstone {
                                return None;
                            }
                            return Some(next_entry.entry.clone());
                        }
                        current = Rc::clone(next_node);
                    }
                    None => break,
                }
            }
        }
        None
    }

    pub fn delete(&self, key: &[u8]) -> Option<Entry> {
        let seq = {
            let mut s = self.sequence.borrow_mut();
            *s += 1;
            *s
        };

        let mut update: Vec<Rc<RefCell<Node>>> = vec![Rc::clone(&self.head); self.max_level];
        
        let mut node: Rc<RefCell<Node>> = Rc::clone(&self.head);
        for i in (0..self.max_level).rev() {
            loop {
                let next = {
                    let n = node.borrow();
                    n.forward[i].as_ref().map(|n| Rc::clone(n))
                };
                match next {
                    Some(ref next_node) => {
                        let next_entry = next_node.borrow();
                        if next_entry.entry.key > key.to_vec() {
                            break;
                        }
                        if next_entry.entry.key == key.to_vec() && next_entry.entry.value_type != ValueType::Tombstone {
                            update[i] = Rc::clone(next_node);
                        }
                        node = Rc::clone(next_node);
                    }
                    None => break,
                }
            }
        }

        let found = {
            let first = self.head.borrow();
            if let Some(ref f) = first.forward[0] {
                let e = f.borrow();
                e.entry.key == key.to_vec()
            } else {
                false
            }
        };

        if found {
            for i in 0..self.max_level {
                let should_remove = {
                    let n = update[i].borrow();
                    if let Some(ref f) = n.forward[i] {
                        f.borrow().entry.key == key.to_vec()
                    } else {
                        false
                    }
                };
                if should_remove {
                    let next = {
                        let n = update[i].borrow();
                        n.forward[i].as_ref().map(|f| {
                            let nf = f.borrow();
                            nf.forward[i].clone()
                        })
                    };
                    update[i].borrow_mut().forward[i] = next.unwrap_or(None);
                }
            }
            *self.length.borrow_mut() -= 1;
        }

        Some(Entry::tombstone(key.to_vec(), seq))
    }

    pub fn iter(&self) -> SkipListIterator {
        let first = {
            let h = self.head.borrow();
            h.forward[0].clone()
        };
        SkipListIterator {
            current: first,
        }
    }

    pub fn len(&self) -> usize {
        *self.length.borrow()
    }

    pub fn is_empty(&self) -> bool {
        *self.length.borrow() == 0
    }

    pub fn get_all_entries(&self) -> Vec<Entry> {
        let mut entries = Vec::new();
        let mut current = self.head.borrow().forward[0].clone();
        while let Some(node) = current {
            entries.push(node.borrow().entry.clone());
            current = node.borrow().forward[0].clone();
        }
        entries
    }

    pub fn get_sequence(&self) -> u64 {
        *self.sequence.borrow()
    }
}

impl Node {
    fn new_dummy(level: usize) -> Self {
        let mut forward = Vec::with_capacity(level);
        for _ in 0..level {
            forward.push(None);
        }
        Self {
            entry: Entry::new(Vec::new(), Vec::new(), 0),
            forward,
        }
    }
}

pub struct SkipListIterator {
    current: Option<Rc<RefCell<Node>>>,
}

impl Iterator for SkipListIterator {
    type Item = Entry;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(ref node) = self.current {
            let next_node = node.borrow().forward[0].clone();
            let entry = node.borrow().entry.clone();
            self.current = next_node;
            Some(entry)
        } else {
            None
        }
    }
}

impl fmt::Debug for SkipList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SkipList(len: {})", self.len())
    }
}
