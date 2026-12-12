# M7.R1 Parallel sum and scaling

Module 7: Real parallelism, Send/Sync and atomics. Context and Python contrast: `../README.md`.

Task: sum the `u64` values `0..100_000_000` stored in a `Vec`, splitting the slice across 1, 2, 4, 8 threads with `std::thread::scope`. Time each run in release mode. Write the same program in Python with `threading` and with `multiprocessing`.

Input: `(0..100_000_000u64).collect::<Vec<_>>()`

Expected output, Rust:

```
threads=1 sum=4999999950000000 time=<ms>
threads=2 sum=4999999950000000 time=<ms>
threads=4 sum=4999999950000000 time=<ms>
threads=8 sum=4999999950000000 time=<ms>
```

The property that must hold: Rust time drops as threads increase, up to the core count or memory bandwidth; Python `threading` time does not drop.

Rules: no crates in Rust.

Explain: why scoped threads can borrow the vector and `thread::spawn` cannot; the cause of the Rust plateau; why Python `threading` does not scale for this task and what `multiprocessing` pays to scale.
