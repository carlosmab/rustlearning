# M6.R4 Build `Vec<T>`

Module 6: Unsafe Rust and classic memory bugs. Context and Python contrast: `../README.md`.

Task: implement `MyVec<T>` with `new`, `push`, `pop`, `insert`, `remove`, `len`, `capacity`, `Deref<Target = [T]>`, and `Drop`, using `std::alloc` directly.

Input: push `"a"`, `"b"`, `"c"` (as `String`); `insert(1, "x")`; `remove(0)`; `pop()`. Then a `MyVec<()>` with 1,000 pushes.

Expected output:

```
after pushes: ["a", "b", "c"]
after insert(1, "x"): ["a", "x", "b", "c"]
remove(0): a
pop: Some("c")
final: ["x", "b"] len=2
zst: len=1000 cap=18446744073709551615
```

Rules: no `Vec` inside `MyVec`; Miri reports no UB and no leaks.

Explain: the invariants among pointer, capacity, and length; why zero-sized types need a separate path and report `usize::MAX` capacity; why `PhantomData<T>` is needed for the drop checker.
