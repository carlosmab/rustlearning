# Module 2: Ownership and borrowing

The borrow checker enforces one rule: at any point, a value has either any number of shared references (`&T`) or exactly one mutable reference (`&mut T`), never both. This rule, aliasing XOR mutation, removes iterator invalidation, use-after-free, and data races at compile time. Borrows end at their last use (non-lexical lifetimes), not at the end of the block.

**Python contrast**: any number of Python names can alias the same list and mutate it. Mutating a list while iterating silently skips elements, and a dict raises `RuntimeError: dictionary changed size during iteration` at runtime. Rust rejects both programs at compile time.

**Rustlings consolidation**: `move_semantics`, `structs`, `strings`, `hashmaps`.

**Recall drill**

1. State the borrowing rule in one sentence.
2. Which runtime bugs does that rule remove? Give a concrete example of each.
3. What are non-lexical lifetimes?
4. Why does `split_at_mut` exist?
5. What is a reborrow?
6. What happens in Python when you append to a list while iterating it?
