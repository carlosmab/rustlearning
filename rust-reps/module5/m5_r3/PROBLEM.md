# M5.R3 Leak by cycle

Module 5: Smart pointers and interior mutability. Context and Python contrast: `../README.md`.

Task: build two nodes `a` and `b` of type `Rc<RefCell<Node>>`, where `Node` has a `name`, a `next: Option<Rc<RefCell<Node>>>`, and a `Drop` that prints `drop <name>`. Set `a.next = b` and `b.next = a`, then print `end of main`. Then change the back link to `prev: Option<Weak<RefCell<Node>>>`.

Input: the two versions above.

Expected output, strong cycle:

```
end of main
```

Expected output, with `Weak`:

```
end of main
drop a
drop b
```

Explain: why the strong version never drops; why `a` drops before `b` in the `Weak` version; why a leak is not a memory-safety violation in Rust; how Python's `gc` module reclaims the same cycle.
