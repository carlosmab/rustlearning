# M8.R3 Future sizes and `Pin`

Module 8: Async internals. Context and Python contrast: `../README.md`.

Task: print `size_of_val` of the future returned by each function below. Then write a self-referential struct (a `String` plus a raw pointer into it), move it, and read through the pointer under Miri.

Input:

```
async fn small() { std::future::ready(()).await; }
async fn holds_across() { let buf = [0u8; 1024]; std::future::ready(()).await; println!("{}", buf.len()); }
async fn after_await() { std::future::ready(()).await; let buf = [0u8; 1024]; println!("{}", buf.len()); }
```

Expected output:

```
small: 2
holds_across: 1026
after_await: 2
```

Explain: why only `holds_across` stores the array in the future; what the extra bytes hold; why `poll` takes `Pin<&mut Self>`; what `Unpin` means.
