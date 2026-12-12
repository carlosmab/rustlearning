# M6.R2 Bug catalogue

Module 6: Unsafe Rust and classic memory bugs. Context and Python contrast: `../README.md`.

Task: write one minimal `unsafe` program per bug and run each under Miri.

Input: five programs: (1) double free of a `Box`; (2) write to index 3 of a `[u8; 3]` with `get_unchecked_mut`; (3) read a `u32` from `MaybeUninit::uninit()` with `assume_init`; (4) return a pointer to a local from a function, then read it; (5) `transmute::<u8, bool>(3)`.

Expected output: Miri reports `Undefined Behavior` for all five. The messages name the cause: (1) and (4) a freed or dead allocation, (2) an out-of-bounds access, (3) uninitialized memory, (5) an invalid value for `bool`.

Explain: for each bug, the safe-Rust rule that prevents it (ownership, bounds checks, definite initialization, lifetimes, type validity).
