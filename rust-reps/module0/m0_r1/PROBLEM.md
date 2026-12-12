# M0.R1 Integer overflow by build profile

Module 0: Toolchain and what the compiler produces. Context and Python contrast: `../README.md`.

Task: read a number `n: u8` from the command line and add it to `base: u8 = 250` four ways: `wrapping_add`, `checked_add`, `saturating_add`, and plain `+`.

Input: `cargo run -- 10`, then `cargo run --release -- 10`

Expected output, release:

```
wrapping: 4
checked: None
saturating: 255
250 + 10 = 4
```

Expected output, debug: the first three lines, then a panic with the message `attempt to add with overflow`.

Rules: the number must come from the command line, so the compiler cannot fold the addition at compile time.

Explain: why debug and release behave differently by default; what Python prints for `250 + 10` and why its integers never overflow; what each of the three explicit methods expresses.
