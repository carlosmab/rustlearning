# Module 9: Compiler restrictions and type-level design

The compiler enforces global rules that keep programs consistent across crates: coherence and the orphan rule (one implementation of a trait per type, worldwide), dyn compatibility (which traits can become trait objects), and `Sized` by default. The same type system can encode program invariants, so invalid states and invalid call orders fail to compile.

**Python contrast**: Python resolves methods at runtime and lets any code monkey-patch any class; protocols and type hints are checked by external tools, never by the interpreter. Rust resolves every trait implementation at compile time, and a type's capabilities are closed over what the crate graph declares.

**Rustlings consolidation**: `macros`, `conversions`, `clippy`.

**Recall drill**

1. What is the orphan rule and what problem does it solve?
2. When can a trait not be used as `dyn Trait`?
3. What is typestate, and what does it cost at runtime?
4. Why is `Sized` the default bound on generic parameters?
5. How does Python find a method at call time, and when is that decided in Rust?
