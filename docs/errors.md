# Errors

`NanasError` lives in [`src/error.rs`](../src/error.rs). It derives `Clone`, `Debug`, and
`thiserror::Error`. It does not implement `laravel::errors::Status`; a wrapper maps its variants
to the statuses its API uses. Handlers can propagate it with `?` when their own error type
implements `From<NanasError>`.

## Result type

`NanasResult<T> = Result<T, NanasError>` ([`src/error.rs:1-2`](../src/error.rs#L1-L2)).

## Variants

| Variant | Cause | Typical trigger |
| --- | --- | --- |
| `InvalidKey { key }` | key empty after trim, longer than 191 bytes, whitespace, or characters outside ASCII alphanumerics and `-`, `_`, `.`, `:` | `create_item`, `add_variant`, `add_modifier`, `create_modifier_group`, `find_item` |
| `InvalidName { name }` | display name empty or longer than 255 bytes | `create_item`, `create_product` (category), `add_variant`, `add_modifier`, `create_modifier_group` |
| `DuplicateKey { key }` | key already belongs to another row | item key, variant key within a product, modifier key within a group, modifier group key |
| `InvalidUnit { unit }` | base unit is not a standard `sawomatang` unit code | `create_item` |
| `InvalidCurrency { currency }` | currency is not three ASCII uppercase letters | `add_modifier`, `set_price` |
| `InvalidAmount { amount }` | price amount is negative | `set_price` |
| `InvalidWindow` | price window ends at or before it starts | `set_price` |
| `MissingLedgerKey { item_id }` | a `Stocked` product item has no ledger key | `create_product` |
| `LedgerKeyRequired { kind, key }` | an ingredient was created without a ledger key | `create_item` |
| `UnexpectedLedgerKey { item_id, mode }` | an item has a ledger key but its stock mode forbids one | `create_product` |
| `WrongItemKind { item_id, expected }` | the item ID does not belong to a product | `create_product` |
| `ItemNotFound(String)` | no item row with that ID | `create_product`, `set_active` with `CatalogTarget::Item` |
| `ProductNotFound(i64)` | no product row with that ID | `add_variant`, `set_price`, `set_active` with `CatalogTarget::Product` |
| `VariantNotFound(i64)` | the variant ID does not belong to the product | `set_price` with a variant from another product |
| `GroupNotFound(String)` | no modifier group with that ID | `add_modifier` |
| `ModifierNotFound(i64)` | no modifier row with that ID | `set_active` with `CatalogTarget::Modifier` |
| `PriceNotFound(i64)` | no active price matches the resolve request | `resolve_price`, `resolve_priced`, `menu` entry resolution |
| `InvalidSelectionRange` | the group selection range is not `0 <= min <= max` with `max >= 1` | `create_modifier_group` |
| `Database(laravel::Error)` | the framework or database failed | any operation when the store fails |

## When they occur

- `create_item`: `InvalidKey`, `InvalidName`, `InvalidUnit`, `DuplicateKey`, `LedgerKeyRequired`,
  `Database`.
- `create_product`: `ItemNotFound`, `WrongItemKind`, `MissingLedgerKey`, `UnexpectedLedgerKey`,
  `DuplicateKey` (a product already exists for the item), `InvalidName` (category),
  `Database`.
- `add_variant`: `ProductNotFound`, `InvalidKey`, `InvalidName`, `DuplicateKey`, `Database`.
- `add_modifier`: `GroupNotFound`, `InvalidKey`, `InvalidName`, `InvalidCurrency`, `DuplicateKey`,
  `Database`.
- `create_modifier_group`: `InvalidSelectionRange`, `InvalidKey`, `InvalidName`, `DuplicateKey`,
  `Database`.
- `set_price`: `ProductNotFound`, `InvalidAmount`, `InvalidWindow`, `VariantNotFound`,
  `InvalidCurrency`, `InvalidKey` (invalid outlet key), `Database`.
- `resolve_price` / `resolve_priced`: `PriceNotFound`, `Database`.
- `menu`: `Database` only; products without a resolvable price are skipped, not an error.
- `set_active`: the matching not-found error for the target, or `Database`.
- Lookups: `InvalidKey` for `find_item` with a malformed key; missing rows return `Ok(None)`.
- Batch lookups and consumer lookups: `Ok(None)` or an empty vector for missing IDs.

## Notes

- Item keys are normalized before lookup, so `find_item` with a malformed key returns
  `InvalidKey`, not `None`.
- Validation happens before the row insert, so a validation error leaves the stored rows
  untouched.
- The `Database` variant wraps a committed or uncommitted framework failure depending on where
  the store call failed.
