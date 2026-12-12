# M3.R4 Variance

Module 3: Lifetimes. Context and Python contrast: `../README.md`.

Task: write `fn longer<'a>(v: &Vec<&'a str>, s: &'a str) -> &'a str` returning whichever of `v[0]` and `s` is longer. Then write `fn append<'a>(v: &mut Vec<&'a str>, s: &'a str)` that pushes `s`. Call both with `v: Vec<&'static str>` and `s` borrowed from a local `String`.

Input: `v = vec!["static"]`, `local = String::from("temporary")`

Expected output, `longer`:

```
temporary
```

Expected compiler error, `append`: `E0597` (`local` does not live long enough).

Explain: why the compiler can shrink `&'static str` to a shorter lifetime behind `&` but not behind `&mut`; the dangling reference `append` would create if it compiled, step by step.
