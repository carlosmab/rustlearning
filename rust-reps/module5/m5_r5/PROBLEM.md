# M5.R5 Doubly linked list

Module 5: Smart pointers and interior mutability. Context and Python contrast: `../README.md`.

Task: implement a doubly linked list of `i32` with `push_front`, `push_back`, `pop_front`, `pop_back`, `len`, and `to_vec`, using `Rc<RefCell<Node>>` for `next` and `Weak<RefCell<Node>>` for `prev`.

Input: `push_back(1)`, `push_back(2)`, `push_front(0)`, `pop_back()`, `push_back(3)`, print, `pop_front()`, print.

Expected output:

```
pop_back: Some(2)
list: [0, 1, 3]
pop_front: Some(0)
list: [1, 3]
len: 2
```

Rules: no `unsafe`.

Explain: every place the borrow checker forced a design change; the runtime cost of each `push` (allocations, count updates, borrow flag checks), to compare with M6.R5.
