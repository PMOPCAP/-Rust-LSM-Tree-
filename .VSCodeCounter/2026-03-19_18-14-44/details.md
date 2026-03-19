# Details

Date : 2026-03-19 18:14:44

Directory e:\\codes\\lsmtree-kv

Total : 99 files,  1633 codes, 0 comments, 330 blanks, all 1963 lines

[Summary](results.md) / Details / [Diff Summary](diff.md) / [Diff Details](diff-details.md)

## Files
| filename | language | code | comment | blank | total |
| :--- | :--- | ---: | ---: | ---: | ---: |
| [lsmtree/README.md](/lsmtree/README.md) | Markdown | 120 | 0 | 41 | 161 |
| [lsmtree/data/wal.log](/lsmtree/data/wal.log) | Log | 1 | 0 | 0 | 1 |
| [lsmtree/src/compaction/mod.rs](/lsmtree/src/compaction/mod.rs) | Rust | 161 | 0 | 36 | 197 |
| [lsmtree/src/engine/mod.rs](/lsmtree/src/engine/mod.rs) | Rust | 175 | 0 | 42 | 217 |
| [lsmtree/src/engine/tests.rs](/lsmtree/src/engine/tests.rs) | Rust | 119 | 0 | 41 | 160 |
| [lsmtree/src/lib.rs](/lsmtree/src/lib.rs) | Rust | 26 | 0 | 5 | 31 |
| [lsmtree/src/main.rs](/lsmtree/src/main.rs) | Rust | 53 | 0 | 5 | 58 |
| [lsmtree/src/memtable/mod.rs](/lsmtree/src/memtable/mod.rs) | Rust | 79 | 0 | 24 | 103 |
| [lsmtree/src/memtable/skiplist.rs](/lsmtree/src/memtable/skiplist.rs) | Rust | 241 | 0 | 31 | 272 |
| [lsmtree/src/memtable/types.rs](/lsmtree/src/memtable/types.rs) | Rust | 47 | 0 | 7 | 54 |
| [lsmtree/src/sstable/bloom.rs](/lsmtree/src/sstable/bloom.rs) | Rust | 84 | 0 | 18 | 102 |
| [lsmtree/src/sstable/mod.rs](/lsmtree/src/sstable/mod.rs) | Rust | 276 | 0 | 40 | 316 |
| [lsmtree/src/wal/mod.rs](/lsmtree/src/wal/mod.rs) | Rust | 165 | 0 | 40 | 205 |
| [lsmtree/target/.rustc\_info.json](/lsmtree/target/.rustc_info.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/aho-corasick-1da483babd4dda47/lib-aho\_corasick.json](/lsmtree/target/debug/.fingerprint/aho-corasick-1da483babd4dda47/lib-aho_corasick.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/aho-corasick-3272f4ddf00caa08/lib-aho\_corasick.json](/lsmtree/target/debug/.fingerprint/aho-corasick-3272f4ddf00caa08/lib-aho_corasick.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/cfg-if-3dcb42ca3a02dcb5/lib-cfg\_if.json](/lsmtree/target/debug/.fingerprint/cfg-if-3dcb42ca3a02dcb5/lib-cfg_if.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/cfg-if-958b7eb6cae6936d/lib-cfg\_if.json](/lsmtree/target/debug/.fingerprint/cfg-if-958b7eb6cae6936d/lib-cfg_if.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/crc32fast-17bfa425368b8715/build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/crc32fast-17bfa425368b8715/build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/crc32fast-2e4e0a73df8ebdf7/run-build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/crc32fast-2e4e0a73df8ebdf7/run-build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/crc32fast-777e13c5e92bc567/lib-crc32fast.json](/lsmtree/target/debug/.fingerprint/crc32fast-777e13c5e92bc567/lib-crc32fast.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/crc32fast-a5e5d95f5b15d17d/lib-crc32fast.json](/lsmtree/target/debug/.fingerprint/crc32fast-a5e5d95f5b15d17d/lib-crc32fast.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/env\_filter-384c0bb9f2a4296b/lib-env\_filter.json](/lsmtree/target/debug/.fingerprint/env_filter-384c0bb9f2a4296b/lib-env_filter.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/env\_filter-c4c897db91b10063/lib-env\_filter.json](/lsmtree/target/debug/.fingerprint/env_filter-c4c897db91b10063/lib-env_filter.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/env\_logger-07f4fd36076a6db3/lib-env\_logger.json](/lsmtree/target/debug/.fingerprint/env_logger-07f4fd36076a6db3/lib-env_logger.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/env\_logger-b6d9471d27f18f1c/lib-env\_logger.json](/lsmtree/target/debug/.fingerprint/env_logger-b6d9471d27f18f1c/lib-env_logger.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/fastrand-22edc8bee5dabae0/lib-fastrand.json](/lsmtree/target/debug/.fingerprint/fastrand-22edc8bee5dabae0/lib-fastrand.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/fastrand-8a484cf58725ee26/lib-fastrand.json](/lsmtree/target/debug/.fingerprint/fastrand-8a484cf58725ee26/lib-fastrand.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-0d48d4f036b49a17/build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/getrandom-0d48d4f036b49a17/build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-2f189dc0b20ebb23/lib-getrandom.json](/lsmtree/target/debug/.fingerprint/getrandom-2f189dc0b20ebb23/lib-getrandom.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-5018978d4ed1b51e/lib-getrandom.json](/lsmtree/target/debug/.fingerprint/getrandom-5018978d4ed1b51e/lib-getrandom.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-5b777e11749edbf3/run-build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/getrandom-5b777e11749edbf3/run-build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-663e9d839bf0b9d2/lib-getrandom.json](/lsmtree/target/debug/.fingerprint/getrandom-663e9d839bf0b9d2/lib-getrandom.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-7d55f3ffe8ac10d8/lib-getrandom.json](/lsmtree/target/debug/.fingerprint/getrandom-7d55f3ffe8ac10d8/lib-getrandom.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-b688ac31823a154b/build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/getrandom-b688ac31823a154b/build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-b8706112f52fa978/run-build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/getrandom-b8706112f52fa978/run-build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-c07c3a2acb7580a3/lib-getrandom.json](/lsmtree/target/debug/.fingerprint/getrandom-c07c3a2acb7580a3/lib-getrandom.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/getrandom-d6194019b7428d16/lib-getrandom.json](/lsmtree/target/debug/.fingerprint/getrandom-d6194019b7428d16/lib-getrandom.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lock\_api-5dd2d45c13b27164/lib-lock\_api.json](/lsmtree/target/debug/.fingerprint/lock_api-5dd2d45c13b27164/lib-lock_api.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lock\_api-b68cb22ff79530ea/lib-lock\_api.json](/lsmtree/target/debug/.fingerprint/lock_api-b68cb22ff79530ea/lib-lock_api.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/log-755f56818b92faee/lib-log.json](/lsmtree/target/debug/.fingerprint/log-755f56818b92faee/lib-log.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/log-fb1ecf28cd9a4abf/lib-log.json](/lsmtree/target/debug/.fingerprint/log-fb1ecf28cd9a4abf/lib-log.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-18912fc161588e20/test-bin-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-18912fc161588e20/test-bin-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-39a53710f7e3623d/test-lib-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-39a53710f7e3623d/test-lib-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-5624a474948fbf15/lib-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-5624a474948fbf15/lib-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-563ae257452a8b90/bin-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-563ae257452a8b90/bin-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-5eec7c8887fefb2c/test-bin-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-5eec7c8887fefb2c/test-bin-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-60f57180946ce3cb/lib-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-60f57180946ce3cb/lib-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-652aadce0b217a46/lib-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-652aadce0b217a46/lib-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-7367085cbdc57eb0/bin-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-7367085cbdc57eb0/bin-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-8ae46ed3b646faf9/test-lib-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-8ae46ed3b646faf9/test-lib-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-974f9ed9996cfdf8/lib-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-974f9ed9996cfdf8/lib-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/lsmtree-aa3bec090f94cd09/bin-lsmtree.json](/lsmtree/target/debug/.fingerprint/lsmtree-aa3bec090f94cd09/bin-lsmtree.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/memchr-0618b7abc2c0c1b1/lib-memchr.json](/lsmtree/target/debug/.fingerprint/memchr-0618b7abc2c0c1b1/lib-memchr.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/memchr-6fa30735eda4ed40/lib-memchr.json](/lsmtree/target/debug/.fingerprint/memchr-6fa30735eda4ed40/lib-memchr.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/once\_cell-004fc2942ede91e9/lib-once\_cell.json](/lsmtree/target/debug/.fingerprint/once_cell-004fc2942ede91e9/lib-once_cell.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/once\_cell-af099ac643607bd7/lib-once\_cell.json](/lsmtree/target/debug/.fingerprint/once_cell-af099ac643607bd7/lib-once_cell.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/parking\_lot-9ec996e874269e04/lib-parking\_lot.json](/lsmtree/target/debug/.fingerprint/parking_lot-9ec996e874269e04/lib-parking_lot.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/parking\_lot-e818cdfec29d9319/lib-parking\_lot.json](/lsmtree/target/debug/.fingerprint/parking_lot-e818cdfec29d9319/lib-parking_lot.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/parking\_lot\_core-6199ab54f6c75a56/lib-parking\_lot\_core.json](/lsmtree/target/debug/.fingerprint/parking_lot_core-6199ab54f6c75a56/lib-parking_lot_core.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/parking\_lot\_core-82a53b35fb626481/run-build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/parking_lot_core-82a53b35fb626481/run-build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/parking\_lot\_core-ccbe220e1557a0b4/build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/parking_lot_core-ccbe220e1557a0b4/build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/parking\_lot\_core-f4322f0ed5f91548/lib-parking\_lot\_core.json](/lsmtree/target/debug/.fingerprint/parking_lot_core-f4322f0ed5f91548/lib-parking_lot_core.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/ppv-lite86-5638c2e84dacf6c4/lib-ppv\_lite86.json](/lsmtree/target/debug/.fingerprint/ppv-lite86-5638c2e84dacf6c4/lib-ppv_lite86.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/ppv-lite86-85666639cfef8e7b/lib-ppv\_lite86.json](/lsmtree/target/debug/.fingerprint/ppv-lite86-85666639cfef8e7b/lib-ppv_lite86.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/quickcheck-cbb6fb9f05bff25e/lib-quickcheck.json](/lsmtree/target/debug/.fingerprint/quickcheck-cbb6fb9f05bff25e/lib-quickcheck.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/quickcheck-f0ab1e6c782d2649/lib-quickcheck.json](/lsmtree/target/debug/.fingerprint/quickcheck-f0ab1e6c782d2649/lib-quickcheck.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand-3ccdcd096ee6af45/lib-rand.json](/lsmtree/target/debug/.fingerprint/rand-3ccdcd096ee6af45/lib-rand.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand-6f8846036da3f68b/lib-rand.json](/lsmtree/target/debug/.fingerprint/rand-6f8846036da3f68b/lib-rand.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand-779140fdb4ac40e7/lib-rand.json](/lsmtree/target/debug/.fingerprint/rand-779140fdb4ac40e7/lib-rand.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand-8b5014d7787f5323/lib-rand.json](/lsmtree/target/debug/.fingerprint/rand-8b5014d7787f5323/lib-rand.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand\_chacha-b1746525499ebaa5/lib-rand\_chacha.json](/lsmtree/target/debug/.fingerprint/rand_chacha-b1746525499ebaa5/lib-rand_chacha.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand\_chacha-c9a737bc84efbb9d/lib-rand\_chacha.json](/lsmtree/target/debug/.fingerprint/rand_chacha-c9a737bc84efbb9d/lib-rand_chacha.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand\_core-4d0e86afcbdcdfd8/lib-rand\_core.json](/lsmtree/target/debug/.fingerprint/rand_core-4d0e86afcbdcdfd8/lib-rand_core.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand\_core-9b352dfcf9426b36/lib-rand\_core.json](/lsmtree/target/debug/.fingerprint/rand_core-9b352dfcf9426b36/lib-rand_core.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand\_core-a58c614880ac95aa/lib-rand\_core.json](/lsmtree/target/debug/.fingerprint/rand_core-a58c614880ac95aa/lib-rand_core.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/rand\_core-dbee3a8f1a076587/lib-rand\_core.json](/lsmtree/target/debug/.fingerprint/rand_core-dbee3a8f1a076587/lib-rand_core.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/regex-5cbc94f764baf7db/lib-regex.json](/lsmtree/target/debug/.fingerprint/regex-5cbc94f764baf7db/lib-regex.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/regex-80cb24699c4b34db/lib-regex.json](/lsmtree/target/debug/.fingerprint/regex-80cb24699c4b34db/lib-regex.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/regex-automata-30cda6106a813744/lib-regex\_automata.json](/lsmtree/target/debug/.fingerprint/regex-automata-30cda6106a813744/lib-regex_automata.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/regex-automata-60507513e7931cdf/lib-regex\_automata.json](/lsmtree/target/debug/.fingerprint/regex-automata-60507513e7931cdf/lib-regex_automata.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/regex-syntax-19d656a171ee46fd/lib-regex\_syntax.json](/lsmtree/target/debug/.fingerprint/regex-syntax-19d656a171ee46fd/lib-regex_syntax.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/regex-syntax-6662423bfce4ed29/lib-regex\_syntax.json](/lsmtree/target/debug/.fingerprint/regex-syntax-6662423bfce4ed29/lib-regex_syntax.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/scopeguard-3db0fba300fb4994/lib-scopeguard.json](/lsmtree/target/debug/.fingerprint/scopeguard-3db0fba300fb4994/lib-scopeguard.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/scopeguard-723ece37078a7d55/lib-scopeguard.json](/lsmtree/target/debug/.fingerprint/scopeguard-723ece37078a7d55/lib-scopeguard.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/smallvec-c00a2b490e97c741/lib-smallvec.json](/lsmtree/target/debug/.fingerprint/smallvec-c00a2b490e97c741/lib-smallvec.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/smallvec-fc01c0a1772c31d5/lib-smallvec.json](/lsmtree/target/debug/.fingerprint/smallvec-fc01c0a1772c31d5/lib-smallvec.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/tempfile-4c16f1f65ecb4992/lib-tempfile.json](/lsmtree/target/debug/.fingerprint/tempfile-4c16f1f65ecb4992/lib-tempfile.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/tempfile-df9cb0ff84cd5895/lib-tempfile.json](/lsmtree/target/debug/.fingerprint/tempfile-df9cb0ff84cd5895/lib-tempfile.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/tempfile-e3b926f3d4df974f/lib-tempfile.json](/lsmtree/target/debug/.fingerprint/tempfile-e3b926f3d4df974f/lib-tempfile.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/tempfile-f6f09d0d01b43f03/lib-tempfile.json](/lsmtree/target/debug/.fingerprint/tempfile-f6f09d0d01b43f03/lib-tempfile.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/windows-link-21627c4766c4452c/lib-windows\_link.json](/lsmtree/target/debug/.fingerprint/windows-link-21627c4766c4452c/lib-windows_link.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/windows-link-d02a446b2892e7ab/lib-windows\_link.json](/lsmtree/target/debug/.fingerprint/windows-link-d02a446b2892e7ab/lib-windows_link.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/windows-sys-6eb3bb0c94ea32a7/lib-windows\_sys.json](/lsmtree/target/debug/.fingerprint/windows-sys-6eb3bb0c94ea32a7/lib-windows_sys.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/windows-sys-ff596de4d24148c1/lib-windows\_sys.json](/lsmtree/target/debug/.fingerprint/windows-sys-ff596de4d24148c1/lib-windows_sys.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/zerocopy-0448c787d8267f5e/lib-zerocopy.json](/lsmtree/target/debug/.fingerprint/zerocopy-0448c787d8267f5e/lib-zerocopy.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/zerocopy-5115e715d173a9df/run-build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/zerocopy-5115e715d173a9df/run-build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/zerocopy-94630a28488ac64a/build-script-build-script-build.json](/lsmtree/target/debug/.fingerprint/zerocopy-94630a28488ac64a/build-script-build-script-build.json) | JSON | 1 | 0 | 0 | 1 |
| [lsmtree/target/debug/.fingerprint/zerocopy-f6b79b9d297c1026/lib-zerocopy.json](/lsmtree/target/debug/.fingerprint/zerocopy-f6b79b9d297c1026/lib-zerocopy.json) | JSON | 1 | 0 | 0 | 1 |

[Summary](results.md) / Details / [Diff Summary](diff.md) / [Diff Details](diff-details.md)