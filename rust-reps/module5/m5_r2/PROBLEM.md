# M5.R2 Shared ownership

Module 5: Smart pointers and interior mutability. Context and Python contrast: `../README.md`.

Task: create `shared = Rc::new(Noisy("shared"))`. Clone it into `a`, then into `b`, then drop `a`, then drop `b`, printing `Rc::strong_count(&shared)` after each step. Then drop `shared`.

Input: the sequence above.

Expected output:

```
after create: 1
after clone a: 2
after clone b: 3
after drop a: 2
after drop b: 1
drop shared
size_of::<Rc<String>>() = 8
```

Explain: where the count lives in memory, given that `Rc` is 8 bytes; why `Rc` is not `Send`; how this count matches what `sys.getrefcount` reports in Python.
