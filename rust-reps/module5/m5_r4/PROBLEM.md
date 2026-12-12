# M5.R4 Runtime borrow checking

Module 5: Smart pointers and interior mutability. Context and Python contrast: `../README.md`.

Task: create `RefCell::new(1u32)`, hold a `borrow()`, and call `try_borrow_mut()` while it is held. Then build a counter with `Cell<u32>` and increment it 3 times. Print the sizes. Finally, call `borrow_mut()` while a `borrow()` is held.

Input: the steps above.

Expected output:

```
try_borrow_mut: RefCell already borrowed
cell counter: 3
size_of::<RefCell<u32>>() = 16
size_of::<Cell<u32>>() = 4
```

Expected final step: a panic with the message `RefCell already borrowed`.

Explain: what the extra 12 bytes in `RefCell<u32>` hold; why `Cell` needs no runtime check; why neither type is `Sync`.
