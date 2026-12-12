# M0.R3 Reading MIR

Module 0: Toolchain and what the compiler produces. Context and Python contrast: `../README.md`.

Task: write `fn consume(s: String) -> usize` that returns the length. In `main`, create `String::from("hello")`, pass it to `consume`, and print the result. Emit MIR with `cargo rustc -- --emit=mir` or the MIR view on Compiler Explorer.

Input: the string `"hello"`.

Expected output:

```
5
```

Plus, in `NOTES.md`: the MIR line containing `move _N` for the call, and the line containing `drop(_N)` inside `consume`.

Explain: which function frees the heap buffer and why it is that one; what the MIR shows that the source does not.
