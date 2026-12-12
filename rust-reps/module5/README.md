# Module 5: Smart pointers and interior mutability

When single ownership does not fit the data shape, Rust provides explicit types that move checks or ownership tracking to runtime: `Box` (single owner on the heap), `Rc`/`Arc` (reference-counted shared ownership), `Weak` (non-owning handle), and `Cell`/`RefCell`/`Mutex` (mutation through a shared reference). Each one names its cost in the type.

**Python contrast**: every Python object behaves like `Rc<RefCell<T>>`: shared, reference-counted, and mutable through any alias, with the `gc` module collecting cycles and `weakref` providing `Weak`. In Rust, each of those properties is opt-in and visible in the type.

**Rustlings consolidation**: `smart_pointers`.

**Recall drill**

1. Why does a recursive enum need `Box`?
2. `Rc` vs `Arc`: what differs in memory and in thread safety?
3. Why is a memory leak not unsafe in Rust?
4. What state does `RefCell` track, and what happens on violation?
5. When is `Cell` enough?
6. How does Python reclaim a reference cycle, and how does Rust avoid one?
