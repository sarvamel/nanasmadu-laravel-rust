# Internals

Implementation map for `nanasmadu-laravel` `0.1.2` (`6a9411f`). The full tree lives in
[docs/architecture.md](../../../../docs/architecture.md).

## Module map

```text
src/
├── lib.rs                     module declarations and public re-exports
├── provider.rs               NanasmaduServiceProvider: package migrations and discovery
├── error.rs                   NanasError and NanasResult
├── events.rs                  ItemCreated, VariantCreated
├── integration.rs             typed IDs, consumer traits, table/column constants, migration fragments
├── models/                    one model per file: item, product, variant, modifier, modifier_group, price
├── services/catalog/          the Catalog handle and one file per operation
└── support/                   input types, CatalogTarget, MenuEntry, normalization helpers
```

## Core flows

### create_item

Validates the key, name, base unit, and ledger key, rejects a duplicate item key, inserts the
`nanasmadu_items` row, then dispatches `ItemCreated` with the new item ID.

### create_product

Loads the item by ID and requires it to be a product. Enforces the ledger-key rule for the stock
mode, rejects a duplicate product for the item, validates the category, then inserts the
`nanasmadu_products` row. No event.

### add_variant

Requires the product to exist, validates the key and name, rejects a duplicate variant key within
the product, inserts the `nanasmadu_variants` row, then dispatches `VariantCreated` with the
variant ID and product ID.

### add_modifier

Requires the group to exist, validates the key, name, and currency, rejects a duplicate modifier
key within the group, inserts the `nanasmadu_modifiers` row. No event.

### create_modifier_group

Validates the selection range (`0 <= min_select <= max_select`, `max_select >= 1`), validates the
key and name, rejects a duplicate group key, inserts the `nanasmadu_modifier_groups` row. No
event.

### set_price

Requires the product to exist, requires a non-negative amount, requires the window to end after
it starts, requires a variant to belong to the product, validates the currency, and validates
the outlet key. Inserts the `nanasmadu_prices` row. No event.

### resolve_price

Loads the price rows for the product, channel, and current time (window covers now), filters by
the requested variant and outlet, then picks the maximum of
`(specificity, starts_at)` where specificity is `2 * variant_match + outlet_match`.

### menu

Loads active products ordered by category, requires an active item for each product, resolves the
price for the product with no variant and the requested outlet, skips products that fail, and
sorts the entries by category then item name.

### set_active

Loads the targeted row by ID and updates only its `active` flag. Missing rows return the
matching not-found error.

### Lookups

`src/services/catalog/find.rs` holds key and ID based lookups plus list operations;
`src/services/catalog/integration.rs` holds typed-ID
lookups, consumer-record lookups, and batch lookups. Missing rows return `Ok(None)` or an empty
vector.

## Normalization helpers

- `normalize_key`: trim, lowercase, reject empty, reject more than 191 bytes, reject whitespace,
  reject characters outside ASCII alphanumerics and `-`, `_`, `.`, `:`.
- `normalize_name`: trim, reject empty, reject more than 255 bytes.
- `normalize_unit`: must be a standard `sawomatang` unit code.
- `normalize_currency`: three ASCII uppercase letters.
- `currency_from_code`: assigns the conventional exponent for common codes (0 for `IDR`,
  `JPY`, `KRW`, `VND`, `CLP`, `ISK`; 3 for `KWD`, `BHD`, `OMR`, `JOD`, `TND`, `IQD`; otherwise 2).

## Events

`ItemCreated { item_id }` is dispatched after the item row is written; `VariantCreated {
variant_id, product_id }` is dispatched after the variant row is written. The events carry the
new row IDs. The package owns no listener registry.

## Consumer integration

The typed IDs wrap stored IDs. `HasCatalogItem` exposes the item ID and an optional variant ID;
`HasCatalogModifier` exposes the modifier ID. The lookup methods accept a consumer record and
return the referenced rows or `None`.

## Concurrency

The package does not open transactions or take row locks. Each store call is its own unit of
work, so a failure can leave earlier writes in place. A wrapper that needs atomic
create-or-check sequences must own the transaction.
