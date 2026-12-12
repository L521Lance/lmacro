This is a silly little macro crate
==================================

Add this to your Cargo.toml
```toml
[dependencies]
lmacro = "0.1.*"
```

## Macros

### Lmat
Expression example
```rust
assert_eq!(lmat!("$(1+1)"), "2");
```
Format example
```rust
assert_eq!(lmat!("0x${:X}(256)"), "0xFF");
```
Escaping escape
```rust
assert_eq!(lmat!("'$$'"), "'$'");
```
Custom escape
```rust
assert_eq!(lmat!("ESC(1+1)", "ESC"), "2");
```
---

## License
MIT License
