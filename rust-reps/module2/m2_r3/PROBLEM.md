# M2.R3 Two mutable views

Module 2: Ownership and borrowing. Context and Python contrast: `../README.md`.

Task: write `fn swap_extremes(v: &mut [i32])` that splits the slice at `len / 2` and swaps the largest value of the first half with the smallest value of the second half, holding one `&mut` into each half at the same time.

Input: `[3, 9, 1, 7, 4, 8, 2, 6]` and `[5, 1, 4, 2, 3]`

Expected output:

```
[3, 2, 1, 7, 4, 8, 9, 6]
[2, 1, 4, 5, 3]
```

Rules: no `unsafe`; use `split_at_mut` and `std::mem::swap`.

Explain: why `let a = &mut v[i]; let b = &mut v[j];` is rejected even when `i != j`; what `split_at_mut` guarantees that the checker cannot prove from indices.
