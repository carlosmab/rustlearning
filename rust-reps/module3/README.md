# Module 3: Lifetimes

A lifetime is the region of code where a reference is valid. Lifetime annotations generate no code; they describe relationships between references so the compiler can check that no reference outlives its referent. Elision rules fill in the common cases, and `'static` means the referent lives for the whole program or the type owns all its data.

**Python contrast**: Python has no dangling references because any reference keeps its object alive through the reference count, paid for at runtime on every assignment. Rust proves validity at compile time and pays nothing at runtime, at the cost of annotations when relationships are ambiguous.

**Rustlings consolidation**: `lifetimes`.

**Recall drill**

1. What does a lifetime annotation change in the generated code?
2. State the three elision rules.
3. Difference between `&'static T` and `T: 'static`.
4. Why is `&mut T` invariant in `T`?
5. How does Python prevent a dangling reference, and what does that cost?
