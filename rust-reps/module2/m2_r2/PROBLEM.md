# M2.R2 Returning references

Module 2: Ownership and borrowing. Context and Python contrast: `../README.md`.

Task: write `fn longest_word(text: &str) -> &str`. Then write `fn shout(text: &str) -> &str` that builds an uppercase `String` inside the function and returns a reference to it. Record the error, then fix `shout` so it compiles.

Input: `"rust makes memory safety practical"` for `longest_word`, and `"practical"` for `shout`.

Expected compiler error, first `shout`: `E0515` (cannot return reference to local variable).

Expected output:

```
longest: practical
shout: PRACTICAL
```

Explain: why `longest_word` can return a `&str` and the first `shout` cannot; where each returned value lives in memory.
