# M1.R5 RAII guard

Module 1: Memory model, values, moves and drop. Context and Python contrast: `../README.md`.

Task: build `struct Guard(&'static str)` that prints `enter <name>` when created and `exit <name>` when dropped. Use it in three functions: `normal` returns at the end, `early` returns from the middle, and `panicking` calls `panic!("boom")`. Call `panicking` through `std::panic::catch_unwind`.

Input: the calls `normal()`, `early()`, `panicking()`.

Expected output on stdout:

```
enter normal
exit normal
enter early
exit early
enter panicking
exit panicking
caught panic: boom
```

Explain: why `exit panicking` prints during the panic; what changes with `panic = "abort"`; which Python construct provides the same guarantee, and how it differs in when cleanup runs.
