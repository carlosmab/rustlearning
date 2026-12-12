# M9.R1 Orphan rule

Module 9: Compiler restrictions and type-level design. Context and Python contrast: `../README.md`.

Task: implement `std::fmt::Display` for `Vec<u8>` so it prints bytes as hex, and record the error. Fix it with `struct Hex(Vec<u8>)`. Then define `trait Describe`, add a blanket `impl<T: Display> Describe for T`, add `impl Describe for String`, and record the error.

Input: `vec![222, 173, 190, 239]`

Expected compiler errors: `E0117` (only traits defined in the current crate can be implemented for types defined outside of the crate) and `E0119` (conflicting implementations of trait `Describe` for type `String`).

Expected output, newtype version:

```
hex: deadbeef
```

Explain: what would break if two crates could each implement `Display` for `Vec<u8>`; why the blanket impl already covers `String`; how Python lets any module patch any class.
