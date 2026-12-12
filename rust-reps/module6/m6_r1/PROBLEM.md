# M6.R1 Use-after-free on demand

Module 6: Unsafe Rust and classic memory bugs. Context and Python contrast: `../README.md`.

Task: create `Box::new(42u64)`, turn it into a raw pointer with `Box::into_raw`, free it with `drop(Box::from_raw(p))`, then read `*p` and print it. Run it three ways: `cargo run`, `cargo +nightly miri run`, and with AddressSanitizer.

Input: the value `42`.

Expected output:

```
normal run:  value after free: <any number, often 42>
Miri:        error: Undefined Behavior: ... has been freed ...
ASan:        ERROR: AddressSanitizer: heap-use-after-free ...
```

Explain: why the normal run can print 42 and look correct; why undefined behavior lets the optimizer break code far from the bug; which safe-Rust rule makes this program impossible without `unsafe`.
