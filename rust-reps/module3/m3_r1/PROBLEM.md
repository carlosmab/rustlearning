# M3.R1 Annotating relationships

Module 3: Lifetimes. Context and Python contrast: `../README.md`.

Task: write `fn pick(x: &str, y: &str, first: bool) -> &str` that returns `x` when `first` is true, else `y`. Add the lifetime annotations it needs. Then write a caller where `y` is a `String` created in an inner block, the result is assigned inside that block, and the result is printed after the block.

Input: `pick("left", "right", true)` and `pick("left", "right", false)`

Expected output:

```
left
right
```

Expected compiler error, inner-block caller: `E0597` (`y` does not live long enough).

Explain: why the signature without annotations is rejected; what the annotated signature promises the caller; why the caller fails even though `first` is `true`.
