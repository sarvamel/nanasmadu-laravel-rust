# nanasmadu-laravel-rust

Package Laravel for Rust untuk item, produk, varian, modifier, dan harga pada backend kafe `kedondongmasam`.

- Crate: `nanasmadu-laravel`
- Provider: `NanasMaduServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p nanasmadu-laravel --all-targets --features sqlite
cargo clippy -p nanasmadu-laravel --all-targets --features sqlite -- -D warnings
```
