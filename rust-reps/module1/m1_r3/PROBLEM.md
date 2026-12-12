# M1.R3 Moves and Copy

Module 1: Memory model, values, moves and drop. Context and Python contrast: `../README.md`.

Task: write `fn takes(s: String)` that prints its argument. Call it with `s`, then print `s` in `main`. Record the error. Repeat with `n: u64 = 42` and with `struct Point { x: i32, y: i32 }` deriving `Clone, Copy`. Then try to derive `Copy` on `struct Named { name: String }`.

Input: `"hi"`, `42`, `Point { x: 1, y: 2 }`

Expected compiler errors: `E0382` (borrow of moved value: `s`) and `E0204` (the trait `Copy` cannot be implemented for this type).

Expected output, after removing the two failing lines:

```
took: hi
n after call: 42
point after call: (1, 2)
```

Explain: what bytes a move copies; why a type that owns heap memory cannot be `Copy`; what Python's `b = a` copies, compared to Rust's `let b = a;`.
