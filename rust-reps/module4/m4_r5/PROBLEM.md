# M4.R5 Zero-cost iterators

Module 4: Types as memory guarantees. Context and Python contrast: `../README.md`.

Task: compute the sum of the squares of the even numbers twice: with `iter().filter().map().sum()`, and with an indexed `while` loop. Compare the release assembly of both on Compiler Explorer.

Input: `vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]`

Expected output:

```
iterator: 220
indexed: 220
```

Plus, in `NOTES.md`: the two assembly listings, with bounds checks marked.

Explain: what the iterator chain compiles to; why the indexed version has bounds checks and the iterator version does not; what each step of the chain costs in Python.
