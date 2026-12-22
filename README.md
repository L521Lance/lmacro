This is a silly little macro crate
==================================
[<img alt="github" src="https://img.shields.io/badge/github-L521Lance/lmacro-8da0cb?style=for-the-badge&labelColor=555555&logo=github" height="20">](https://github.com/L521Lance/lmacro) [<img alt="crates.io" src="https://img.shields.io/crates/v/lmacro.svg?style=for-the-badge&color=fc8d62&logo=rust&cacheSeconds=0" height="20">](https://crates.io/crates/lmacro) [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-lmacro-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">](https://docs.rs/lmacro)

Add this to your Cargo.toml
```toml
[dependencies]
lmacro = "0.1.7"
```
---
## Macros

### lmat!
Examples
```rust
// Expression example
assert_eq!(lmat!("$(1+1)"), "2");

// Format example
assert_eq!(lmat!("0x${:X}(256)"), "0xFF");

// Escaping escape
assert_eq!(lmat!("'$$'"), "'$'");

// Custom escape
assert_eq!(lmat!("ESC(1+1)", "ESC"), "2");
```
##### Macros that use lmat!
- lprint
- lprintln
- leprint
- leprintln
- lwrite
- lwriteln
- lconcat *lcat*
  ```rust
  assert_eq!(lconcat!("ESC(1+1)","ESC(2+1)","ESC(3+1)" $"ESC"), "234");
  ```
    

### utf32!
Example
```rust
assert_eq!(utf32!("AβC"), ['A', 'β', 'C']);
```


### if_elses!
Example
```rust
let x = 1;
assert_eq!(if_elses!(
    x == 0 => {
        "x is 0"
    },
    x == 1 => {
        "x is 1"
    },
), "x is 1");
let y = 10;
assert_eq!(if_elses!(
    y == 0 => {
        "y is 0"
    },
    y == 1 => {
        "y is 1"
    },
    else => {
        "y is something else"
    },
), "y is something else");
```
---

## License
MIT License