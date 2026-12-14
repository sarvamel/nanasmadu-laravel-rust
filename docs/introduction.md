# Introduction

`nanasmadu-laravel` is a catalogue service for [Laravel for Rust](https://crates.io/crates/laravel-rust).
It stores the item master (ingredients and products), sellable product rows, variants, modifier
groups and modifiers, and price rows per outlet, channel, and time window.

The package is a catalogue. It does not own orders, stock consumption, or recipes. Other packages
reference items by their stable `key`.

## The model

- `Item`: a master row with a stable `key`, a display `name`, a `kind` (`Ingredient` or `Product`),
  a base unit code from the `sawomatang` standard registry, an optional `ledger_key`, and an
  `active` flag.
- `Product`: the sellable row for an item, with a menu `category`, an optional `description`,
  a `stock_mode` (`Prepared`, `Stocked`, or `Service`), and tax/service flags.
- `Variant`: a named variation of a product with a key unique within the product and a menu
  `sort`.
- `ModifierGroup`: a group of modifiers with `min_select`, `max_select`, and `required`.
- `Modifier`: a choice inside a group with a `price_delta` that may be negative and a `currency`.
- `Price`: one price row for a product, with optional variant, outlet, channel, and window
  dimensions.

The tables are prefixed: `nanasmadu_items`, `nanasmadu_products`, `nanasmadu_variants`,
`nanasmadu_modifier_groups`, `nanasmadu_modifiers`, and `nanasmadu_prices`.

## Invariants

1. An item `key` is stable and unique across items; it is the cross-package identity.
2. An ingredient always has a `ledger_key`.
3. A `Stocked` product needs a `ledger_key`; a `Prepared` or `Service` product must not have one.
4. A variant key is unique within its product; a modifier key is unique within its group; a
   modifier group key is unique across groups.
5. A price amount is zero or more; a price window must end after it starts.
6. A price matches the request when its channel matches, its variant and outlet constraints
   match, and its window covers the current time.
7. The most specific matching price wins; equal specificity uses the latest `starts_at`.
8. A menu entry needs an active product, an active item, and a resolvable price.

## Example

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

## Where to go next

- [Installation](installation.md) for setup and driver selection.
- [Usage](usage.md) for every catalogue operation.
- [Architecture](architecture.md) for the module layout.
- [Errors](errors.md) for the error variants.
- [Compatibility](compatibility.md) for versions and drivers.
