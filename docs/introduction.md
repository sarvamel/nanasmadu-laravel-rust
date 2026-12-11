# nanasmadu-laravel

`nanasmadu-laravel` menyimpan item master, produk, varian, modifier, dan harga untuk
backend kafe `kedondongmasam`.

Provider `NanasMaduServiceProvider` mendaftarkan enam tabel: `nanas_items`,
`nanas_products`, `nanas_variants`, `nanas_modifier_groups`, `nanas_modifiers`, dan
`nanas_prices`.

```rust
use laravel::Application;
use nanasmadu_laravel::NanasMaduServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(NanasMaduServiceProvider);
    })
    .create();
```

## Membuat katalog

```rust
use nanasmadu_laravel::{Catalog, Channel, NewItem, NewPrice, NewProduct, StockMode};

let catalog = Catalog::new();

let bean = catalog
    .create_item(NewItem::ingredient("bean-arabica", "Arabica", "g", "stock:bean"))
    .await?;

let drink = catalog
    .create_item(NewItem::product("kopi-susu", "Kopi Susu", "ml"))
    .await?;

let product = catalog
    .create_product(NewProduct::new(drink.id, "Coffee", StockMode::Prepared))
    .await?;

catalog
    .set_price(NewPrice::new(product.id, Channel::DineIn, 22_000, "IDR"))
    .await?;

assert_eq!(
    catalog
        .resolve_price(product.id, None, None, Channel::DineIn)
        .await?,
    22_000
);
```

## Aturan

- `key` item adalah identitas lintas package. Package lain menyimpan key, bukan ID.
- Ingredient selalu punya `ledger_key`; produk `Stocked` wajib punya, produk `Prepared`
  dan `Service` dilarang punya.
- `Stocked` memakai saldo stok, `Prepared` dibuat dari resep, `Service` tidak menyentuh
  stok sama sekali.
- Harga berada di `nanas_prices` dengan dimensi opsional: varian, outlet, channel, dan
  jendela waktu. Harga paling spesifik menang.
- `Catalog::menu` mengembalikan `MenuEntry` berisi produk, item, dan `Money` dari
  `dukupalembang`.

## Instalasi

Selama package belum dipublikasikan, gunakan path dependency ke direktori sibling:

```toml
[dependencies]
nanasmadu-laravel = { path = "../nanasmadu-laravel-rust" }
```
