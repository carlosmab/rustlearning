# M7.R6 False sharing

Module 7: Real parallelism, Send/Sync and atomics. Context and Python contrast: `../README.md`.

Task: give each of 8 threads its own `AtomicU64` in an array and have each thread increment its own counter 100,000,000 times with `Relaxed`. Repeat with each counter wrapped in `#[repr(align(128))] struct Padded(AtomicU64)`. Time both.

Input: 8 threads × 100,000,000 increments.

Expected output:

```
packed: <ms> ms
padded: <ms> ms
cache line: 64 bytes
```

The property that must hold: padded is several times faster than packed. Get the cache line size with `getconf LEVEL1_DCACHE_LINESIZE` or `sysctl hw.cachelinesize`.

Explain: why threads that never touch the same counter still slow each other down; why the padding is 128 bytes and not 64.
