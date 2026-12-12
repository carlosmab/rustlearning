# Module 4: Types as memory guarantees

Rust types encode facts about memory: `&T` is never null, `Option<T>` makes absence explicit, enums are tagged unions checked exhaustively, and `Result` makes failure part of the signature. Generics are monomorphized into specialized copies with static dispatch; `dyn Trait` uses a fat pointer with a vtable and dynamic dispatch.

**Python contrast**: in Python, `None` can reach any variable, exceptions propagate without appearing in signatures, and `match` has no exhaustiveness check. Every method call is a runtime lookup on the object's type, which is dynamic dispatch on every call. Rust makes absence and failure part of the type and chooses static dispatch unless `dyn` is written.

**Rustlings consolidation**: `enums`, `options`, `error_handling`, `generics`, `traits`, `iterators`.

**Recall drill**

1. Why is `Option<&T>` the same size as `&T`?
2. What does the `?` operator expand to?
3. Monomorphization vs vtables: cost and benefit of each.
4. What is a fat pointer? Name two kinds.
5. What does "zero-cost abstraction" mean precisely?
6. How does Python dispatch `obj.area()`, and what does Rust do for `T: Shape` and for `dyn Shape`?
