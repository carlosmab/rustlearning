# M9.R4 Const generics and macros

Module 9: Compiler restrictions and type-level design. Context and Python contrast: `../README.md`.

Task: implement `Matrix<const R: usize, const C: usize>([[i64; C]; R])` and `impl Mul<Matrix<K, C>> for Matrix<R, K>`. Write a `macro_rules!` macro `matrix!` that builds a matrix from nested brackets. Multiply two 2×2 matrices and print the rows. Then try to multiply two 2×3 matrices. Inspect the macro expansion with `cargo expand`.

Input: `matrix![[1, 2], [3, 4]] * matrix![[5, 6], [7, 8]]`

Expected output:

```
[19, 22]
[43, 50]
```

Expected compiler error, 2×3 times 2×3: `E0308` (mismatched types).

Rules: a `compile_fail` doctest for the 2×3 case.

Explain: when the dimension check happens; what `macro_rules!` receives as input, compared to a function; what `cargo expand` showed.
