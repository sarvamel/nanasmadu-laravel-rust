# nanasmadu-laravel-rust

Package Laravel for Rust untuk katalog pada backend kafe `kedondongmasam`: item master,
produk, varian, modifier, dan harga per outlet/channel/waktu.

- Crate: `nanasmadu-laravel`
- Provider: `NanasMaduServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Tipe

- `Item`, `ItemKind` (`Ingredient`, `Product`).
- `Product`, `StockMode` (`Prepared`, `Stocked`, `Service`).
- `Variant`, `ModifierGroup`, `Modifier`, `Price`, `Channel`.
- `NewItem`, `NewProduct`, `NewVariant`, `NewModifierGroup`, `NewModifier`, `NewPrice`.
- `MenuEntry`, `Catalog`, `NanasError`.

## Aturan

- `key` item stabil dan dipakai lintas package; tidak pernah berubah setelah dipakai.
- Ingredient wajib punya `ledger_key`. `Stocked` product wajib punya `ledger_key`;
  `Prepared` dan `Service` dilarang punya `ledger_key`.
- Harga disimpan di `nanas_prices`, bukan di item. `resolve_price` memilih harga paling
  spesifik: varian+outlet > varian > outlet > umum. Harga kedaluwarsa dan belum mulai
  diabaikan.
- `menu` hanya memuat produk aktif dengan item aktif dan harga yang bisa di-resolve.
- Tidak ada order, stok, atau resep di package ini.

## Test

```sh
cargo test -p nanasmadu-laravel --all-targets --features sqlite
cargo clippy -p nanasmadu-laravel --all-targets --features sqlite -- -D warnings
```
