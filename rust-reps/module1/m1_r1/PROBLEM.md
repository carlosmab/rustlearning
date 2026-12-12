# M1.R1 Sizes and layout

Module 1: Memory model, values, moves and drop. Context and Python contrast: `../README.md`.

Task: print the size and alignment of each type with `std::mem::size_of` and `align_of`. `S` is `struct S { a: u8, b: u64, c: u8 }`; `C` is the same struct with `#[repr(C)]`.

Input: `u8`, `u64`, `(u8, u64)`, `[u8; 3]`, `&u8`, `&str`, `String`, `Vec<u8>`, `Box<u8>`, `&[u64]`, `Option<u64>`, `Option<Box<u8>>`, `S`, `C`

Expected output:

```
u8: size 1, align 1
u64: size 8, align 8
(u8, u64): size 16, align 8
[u8; 3]: size 3, align 1
&u8: size 8, align 8
&str: size 16, align 8
String: size 24, align 8
Vec<u8>: size 24, align 8
Box<u8>: size 8, align 8
&[u64]: size 16, align 8
Option<u64>: size 16, align 8
Option<Box<u8>>: size 8, align 8
S: size 16, align 8
C: size 24, align 8
```

Rules: write a `macro_rules!` macro or a generic function so each line comes from the type itself, not a hardcoded string.

Explain: what the three words of a `String` are; why `&str` takes 16 bytes and `&u8` takes 8; why `S` and `C` differ by 8 bytes.
