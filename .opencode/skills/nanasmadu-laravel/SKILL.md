---
name: nanasmadu-laravel
description: Use when adding an item master, products, variants, modifier groups and modifiers, prices per outlet/channel/window, or catalog lookups and events to a Laravel for Rust application with nanasmadu-laravel 0.1.2: create catalog rows, resolve the most specific price, build menus, toggle active flags, or resolve typed IDs from consumer records.
---

# nanasmadu-laravel usage

`nanasmadu-laravel` is a catalogue service for `laravel-rust` 0.3.0. It owns the item master
(`nanasmadu_items`), product rows (`nanasmadu_products`), variants (`nanasmadu_variants`),
modifier groups/modifiers, and price rows (`nanasmadu_prices`). It does not own orders or stock.

Package `nanasmadu-laravel` `0.1.2` (library `nanasmadu_laravel`), commit `6a9411f`, Rust 1.99,
edition 2024. This skill is the short path; the source and docs are the authority.

## Use it when

- You need to create items (with ledger-key rules per kind and stock mode), products,
  variants, modifier groups/modifiers, or price rows.
- You need to resolve the most specific price for a product at a variant, outlet, channel, and time.
- You need a menu for an outlet and channel that only includes active rows with resolvable prices.
- A consumer record needs to store a catalogue item/variant/modifier ID.

## Do not use it when

- You need orders, stock consumption, or recipes. Other packages own those.
- You need checkout pricing or discount rules.

## Fast path

1. Add `nanasmadu-laravel = "0.1"` and a `laravel-rust` driver feature.
2. Register `NanasmaduServiceProvider` and run migrations (six prefixed tables).
3. Create the catalogue through `Catalog` operations: `create_item`, `create_product`, `add_variant`,
   `add_modifier`, `create_modifier_group`, `set_price`.
4. Resolve prices with `resolve_price` / `resolve_priced` (most specific wins: variant+outlet > variant > outlet > general).
5. Build menus with `Catalog::menu(outlet, channel)`.
6. Toggle flags with `set_active(CatalogTarget, active)`; keys are stable and cross-package.

## Core rules

- Item `key` is stable and cross-package identity; it is never changed.
- Ingredient must have a `ledger_key`; `Stocked` product must have one; `Prepared` and `Service` products must not.
- Product rows reference their item; variants are unique per product; modifiers unique per group.
- Prices have optional dimensions: variant, outlet, window; `resolve_price` picks the most specific active price at the current time.
- `menu` only includes active products/items with resolvable prices; entries sorted by category then item name.
- `set_active` changes only the `active` flag; history is kept.
- Modifiers: group has `min_select`/`max_select`/`required`; selection range must satisfy `0 <= min <= max`, `max >= 1`.
- Currency codes are three ASCII uppercase letters; base units come from `sawomatang` standard registry.

## Read next

- [README.md](../../../README.md)
- [Introduction](../../../docs/introduction.md)
- [Installation](../../../docs/installation.md)
- [Usage](../../../docs/usage.md)
- [Architecture](../../../docs/architecture.md)
- [Errors](../../../docs/errors.md)
- [Compatibility](../../../docs/compatibility.md)
- [References](references/api.md)
- [Recipes](references/recipes.md)
- [Pitfalls](references/errors-and-pitfalls.md)
- [Internals](references/internals.md)
- [Compatibility reference](references/compatibility.md)
- [Evidence](references/evidence.md)
