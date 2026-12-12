# M4.R1 Niche optimization

Module 4: Types as memory guarantees. Context and Python contrast: `../README.md`.

Task: print the size and alignment of each type. `E` is `enum E { A(u8), B(u64), C }`.

Input: `Option<&u8>`, `Option<Box<u8>>`, `Option<NonZeroU32>`, `Option<u32>`, `Option<bool>`, `Option<Option<bool>>`, `E`

Expected output:

```
Option<&u8>: size 8, align 8
Option<Box<u8>>: size 8, align 8
Option<NonZeroU32>: size 4, align 4
Option<u32>: size 8, align 4
Option<bool>: size 1, align 1
Option<Option<bool>>: size 1, align 1
E: size 16, align 8
```

Explain: where the compiler stores `None` for each of the first three types, and which invalid bit pattern it reuses; why `Option<Option<bool>>` still fits in 1 byte; why `Option<u32>` needs 4 extra bytes.
