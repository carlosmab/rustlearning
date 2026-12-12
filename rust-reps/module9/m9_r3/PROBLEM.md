# M9.R3 Typestate

Module 9: Compiler restrictions and type-level design. Context and Python contrast: `../README.md`.

Task: build `RequestBuilder<U, M>` where `U` is `NoUrl` or `HasUrl` and `M` is `NoMethod` or `HasMethod`, using `PhantomData`. `url()` and `method()` change the type parameters; `send()` exists only on `RequestBuilder<HasUrl, HasMethod>`. Print the sizes of the builder in the first and last states.

Input: `RequestBuilder::new().url("https://example.com").method("GET").send()`

Expected output:

```
sending: GET https://example.com
size before: <N> bytes, size after: <N> bytes
```

The property that must hold: both sizes are the same number.

Rules: a `compile_fail` doctest for `new().send()` and one for `new().url("x").send()`.

Explain: the runtime cost of the state parameters; what `PhantomData` tells the compiler; how the same rule is enforced in Python.
