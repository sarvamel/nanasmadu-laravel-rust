# nanasmadu-laravel

A catalogue service for [Laravel for Rust](https://crates.io/crates/laravel-rust).
`nanasmadu-laravel` stores the item master (ingredients and products), sellable product rows,
variants, modifier groups and modifiers, and price rows per outlet, channel, and time window.

It is a catalogue package: it does not own orders, stock consumption, or recipes. It does not
know what an item, product, variant, or modifier means. Other packages reference items by their
stable `key`.

Package: `nanasmadu-laravel` 0.1.8. Library: `nanasmadu_laravel`. Provider:
`NanasmaduServiceProvider`. Runtime: Rust 1.99, edition 2024, `laravel-rust` 0.3.0.

## Install

```toml
[dependencies]
nanasmadu-laravel = "0.1"
laravel-rust = { version = "0.3", features = ["database-postgres"] }
```

```rust
use laravel::Application;
use nanasmadu_laravel::NanasmaduServiceProvider;

let _app = Application::configure()
    .with_providers(|providers| {
        providers.add(NanasmaduServiceProvider);
    })
    .create();
```

Run `laravel migrate`. The provider registers the package migrations and crate discovery; it
registers no singleton. Construct `Catalog::new()` where a catalogue handle is needed.

The package does not select a database driver. Enable the driver you use on your own
`laravel-rust` dependency, such as `database-postgres` or `database-sqlite`.

## Quick start

```rust
use laravel::Application;
use nanasmadu_laravel::{Catalog, Channel, NewItem, NewPrice, NewProduct, StockMode};

async fn seed(catalog: Catalog) -> Result<(), nanasmadu_laravel::NanasError> {
    let item = catalog
        .create_item(NewItem::product("kopi-susu", "Kopi Susu", "ml"))
        .await?;
    let product = catalog
        .create_product(NewProduct::new(item.id, "Coffee", StockMode::Prepared))
        .await?;
    catalog
        .set_price(NewPrice::new(product.id, Channel::DineIn, 22_000, "IDR"))
        .await?;

    let amount = catalog
        .resolve_price(product.id, None, None, Channel::DineIn)
        .await?;
    assert_eq!(amount, 22_000);
    Ok(())
}
```

## Operations

| Method | Effect |
| --- | --- |
| `create_item(NewItem)` | Create an item master row; ingredients require a ledger key |
| `create_product(NewProduct)` | Create the sellable row for a product item; ledger-key rule follows the stock mode |
| `add_variant(NewVariant)` | Add a variant to a product; the key is unique within the product |
| `add_modifier(NewModifier)` | Add a modifier to a group; the key is unique within the group |
| `create_modifier_group(NewModifierGroup)` | Create a modifier group; the selection range is validated |
| `set_price(NewPrice)` | Store a price row with optional variant, outlet, and window dimensions |
| `resolve_price` / `resolve_priced` | Resolve the most specific active price for a product, variant, outlet, and channel |
| `menu(outlet_key, channel)` | Build a menu of active products with active items and resolvable prices |
| `set_active(CatalogTarget, bool)` | Toggle the active flag of one item, product, variant, modifier, or group |
| `find_item` / `find_item_by_id` / `item_for` | Look up items by key, typed ID, or consumer record |
| `find_product_by_item` / `find_variant_by_id` / `variant_for` | Look up products by item ID and variants by typed ID or consumer record |
| `find_modifier_by_id` / `modifier_for` | Look up modifiers by typed ID or consumer record |
| `items_by_ids` / `variants_by_ids` / `modifiers_by_ids` | Batch lookups by typed IDs |
| `variants` / `modifiers` / `modifier_groups` / `prices` | List rows with a fixed order |

## Rules

- An item `key` is stable and cross-package identity; it is never changed.
- An ingredient always has a `ledger_key`. A `Stocked` product needs one; a `Prepared` or `Service`
  product must not have one.
- Base unit codes come from the `sawomatang` standard registry.
- Currency codes are three ASCII uppercase letters.
- Price specificity: variant+outlet (3) > variant only (2) > outlet only (1) > general (0).
  Equal specificity uses the latest `starts_at`; prices whose window has ended or not started are
  ignored.
- `menu` only includes active products with an active item and a resolvable price; entries are
  sorted by category, then item name.
- `set_active` changes only the `active` flag; history is kept.
- Item keys are unique across items; variant keys are unique within a product; modifier keys are
  unique within a group; modifier group keys are unique across groups.

## Scope

- No orders, stock consumption, or recipes. Those belong to other packages.
- No commands, schedule, configuration, or HTTP status mapping. `NanasError` implements
  `thiserror::Error` only; a wrapper maps its variants to the statuses its API uses.

## Tests

```sh
cargo test -p nanasmadu-laravel --all-targets --features sqlite
cargo test -p nanasmadu-laravel --doc --features sqlite
cargo clippy -p nanasmadu-laravel --all-targets --features sqlite -- -D warnings
cargo fmt --all -- --check
```

## Documentation

- [Introduction](docs/introduction.md)
- [Installation](docs/installation.md)
- [Usage](docs/usage.md)
- [Architecture](docs/architecture.md)
- [Errors](docs/errors.md)
- [Compatibility](docs/compatibility.md)

## License

MIT. See [LICENSE.md](LICENSE.md).
