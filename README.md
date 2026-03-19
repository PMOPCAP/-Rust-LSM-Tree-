# LSM-Tree Key-Value Database

基于 Rust 实现的 LSM-Tree 高性能键值存储引擎。

## 概述

本项目实现了 LSM-Tree (Log-Structured Merge-Tree) 存储引擎的核心功能，是一个轻量级的 KV 数据库核心组件。适合学习存储系统原理或作为嵌入式存储引擎使用。

## 特性

- **MemTable**: 基于跳表实现，内存中 O(log n) 读写
- **WAL**: 预写日志，支持崩溃恢复
- **SSTable**: 分层磁盘存储，包含布隆过滤器和索引
- **Compaction**: 支持 Minor 和 Major 两种合并策略
- **支持的操作**: Set、Get、Delete、Scan

## 架构

```
写入流程:
  Set → MemTable → WAL
           ↓ 满时
      Immutable MemTable
           ↓ Minor Compaction
        SSTable (L0)
           ↓ Major Compaction
        SSTable (L1-Ln)

读取流程:
  Get → MemTable → Immutable → SSTable (新→旧)
```

## 快速开始

### 构建

```bash
cargo build
```

### 使用

```bash
# 写入
cargo run -- set key value

# 读取
cargo run -- get key

# 删除
cargo run -- del key

# 扫描所有
cargo run -- scan

# 运行测试
cargo test
```

### 示例

```bash
cargo run -- set name zhangsan
cargo run -- set age 25
cargo run -- get name    # 输出: zhangsan
cargo run -- scan       # 输出: age: 25
                        #        name: zhangsan
```

## 项目结构

```
src/
├── lib.rs              # 入口和配置定义
├── main.rs             # CLI 测试程序
├── memtable/
│   ├── mod.rs         # MemTable 封装
│   ├── skiplist.rs    # 跳表实现
│   └── types.rs       # Entry 和 ValueType
├── wal/
│   └── mod.rs         # Write-Ahead Logging
├── sstable/
│   ├── mod.rs        # SSTable 读写
│   └── bloom.rs      # 布隆过滤器
├── compaction/
│   └── mod.rs        # Minor/Major Compaction
└── engine/
    ├── mod.rs        # LsmTree 核心引擎
    └── tests.rs      # 单元测试
```

## 配置

可以通过 `Config` 结构体调整参数：

```rust
let config = Config {
    data_dir: PathBuf::from("data"),
    memtable_size_limit: 64 * 1024 * 1024,  // 64MB
    sstable_max_size: 4 * 1024 * 1024,     // 4MB
    num_levels: 4,
    bloom_filter_bits_per_key: 10,
};
```

## 核心概念

### LSM-Tree 优势

| 特性 | B+Tree | LSM-Tree |
|------|--------|----------|
| 写入 | 随机 IO | 顺序 IO ✓ |
| 写放大 | 低 | 较高 |
| 读放大 | 低 | 较高 |

### 适用场景

- 写多读少的场景（日志、监控、消息队列）
- 需要高效顺序写入的场景
- 嵌入式 KV 存储

## 技术细节

### WAL 格式

```
[Magic:4B][Version:4B][Op:1B][Seq:8B][KeyLen:4B][Key][ValueLen:4B][Value]
```

### SSTable 格式

```
[Data Section]
  [KeyLen:4B][Key][ValueLen:4B][Value][Seq:8B][Type:1B]...
[Index Section]
  [KeyLen:4B][Key][Offset:8B]...
[Bloom Filter]
  [Bits...]
[Meta]
  [Metadata...][Magic:8B]
```

## 后续优化方向

- [ ] 后台自动 compaction 线程
- [ ] 并发 compaction
- [ ] 数据压缩支持
- [ ] 性能基准测试
- [ ] 缓存优化

## 依赖

- Rust 2021+
- parking_lot (并发锁)
- crc32fast (布隆过滤器哈希)
- rand (跳表随机层高)

## 许可

MIT License
