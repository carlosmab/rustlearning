# M2.R1 Iterator invalidation

Module 2: Ownership and borrowing. Context and Python contrast: `../README.md`.

Task: for every even element of the vector, append that element times 10 to the same vector. Print the result. Start with the direct version, `for x in &v { if x % 2 == 0 { v.push(x * 10); } }`, and record the error before fixing it.

Input: `vec![1, 2, 3, 4]`

Expected compiler error, first version: `E0502` (cannot borrow `v` as mutable because it is also borrowed as immutable).

Expected output, fixed version:

```
[1, 2, 3, 4, 20, 40]
```

Rules: no `clone()` of the whole vector.

Explain: the exact memory bug the direct version would cause at runtime (connect it to M1.R2); what Python does with the same loop on a list.
