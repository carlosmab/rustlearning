# M6.R5 Unsafe linked list

Module 6: Unsafe Rust and classic memory bugs. Context and Python contrast: `../README.md`.

Task: reimplement the M5.R5 list with `Option<NonNull<Node>>` links and `Box::into_raw` / `Box::from_raw`.

Input: the M5.R5 sequence.

Expected output: identical to M5.R5, and a clean Miri run.

Explain: what Miri's aliasing model (Stacked Borrows or Tree Borrows) reported on your first attempt, if anything; how mixing `&mut` references and raw pointers to the same node creates a violation; the cost per `push` compared to M5.R5.
