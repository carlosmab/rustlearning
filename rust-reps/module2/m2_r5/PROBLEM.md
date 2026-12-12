# M2.R5 Struct with an index

Module 2: Ownership and borrowing. Context and Python contrast: `../README.md`.

Task: build `Inventory` with a `Vec<Item>` and a `HashMap<String, usize>` that maps names to positions. Implement `add(name, qty)`, `restock(name, qty) -> Result<(u32, u32), String>` returning old and new quantities, and a `Display` impl.

Input: `add("apple", 3)`, `add("pear", 5)`, `restock("apple", 10)`, `restock("kiwi", 1)`, then print the inventory.

Expected output:

```
added apple (qty 3)
added pear (qty 5)
restocked apple: 3 -> 13
error: no item named kiwi
inventory: apple=13, pear=5
```

Rules: no `clone()` of keys inside `restock`; no `RefCell`.

Explain: where borrowing `self` as a whole blocked you and how borrowing `self.items` and `self.index` separately resolved it.
