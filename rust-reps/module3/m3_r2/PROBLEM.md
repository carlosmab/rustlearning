# M3.R2 Zero-copy tokenizer

Module 3: Lifetimes. Context and Python contrast: `../README.md`.

Task: build `Tokenizer<'a>` over `&'a str` that implements `Iterator<Item = Token<'a>>`, where `Token` is `Ident(&'a str)`, `Number(&'a str)`, or `Symbol(&'a str)`. Whitespace separates tokens. Install a counting global allocator and print the allocation count during tokenization.

Input: `"let x1 = 42 + y;"`

Expected output:

```
Ident("let")
Ident("x1")
Symbol("=")
Number("42")
Symbol("+")
Ident("y")
Symbol(";")
allocations during tokenization: 0
```

Rules: collect tokens into a pre-allocated `Vec::with_capacity(16)` created before the counter starts.

Explain: why `Token` needs a lifetime parameter; what the compiler forbids if the input `String` is dropped while tokens exist; what a Python tokenizer allocates for each token.
