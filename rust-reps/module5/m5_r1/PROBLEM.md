# M5.R1 Recursive types

Module 5: Smart pointers and interior mutability. Context and Python contrast: `../README.md`.

Task: define `enum Tree { Leaf, Node(i32, Tree, Tree) }` and record the error. Fix it, then implement `insert` (duplicates ignored), `contains`, and an in-order traversal that returns a `Vec<i32>`.

Input: insert `50, 30, 70, 20, 40, 60, 80, 30`; query 60 and 65.

Expected compiler error, first definition: `E0072` (recursive type `Tree` has infinite size).

Expected output:

```
in-order: [20, 30, 40, 50, 60, 70, 80]
contains 60: true
contains 65: false
size_of::<Tree>() = 24
```

Explain: why the first definition has no finite size; how 24 bytes break down (the `i32`, padding, two pointers, and where `Leaf` is stored); where each node lives in memory.
