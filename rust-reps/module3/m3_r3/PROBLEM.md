# M3.R3 The `'static` bound

Module 3: Lifetimes. Context and Python contrast: `../README.md`.

Task: write `fn spawn_logger<T: Debug + Send + 'static>(value: T)` that prints `logged: {value:?}` on a new thread and joins it. Call it three times.

Input: `String::from("owned")`, `"literal"`, and `local.as_str()` where `local` is a `String` in `main`.

Expected output, first two calls:

```
logged: "owned"
logged: "literal"
```

Expected compiler error, third call: `E0597` (`local` does not live long enough; the argument requires it to be borrowed for `'static`).

Explain: the difference between `&'static T` and `T: 'static`; why an owned `String` satisfies `'static`; why `thread::spawn` requires the bound even though this code joins right away.
