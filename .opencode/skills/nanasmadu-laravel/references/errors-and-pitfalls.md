# Errors and pitfalls

Reference summary for `nanasmadu-laravel` `0.1.2` (`6a9411f`). The full matrix lives in
[docs/errors.md](../../../../docs/errors.md).

## Error matrix

| Variant | Typical cause | Fix |
| --- | --- | --- |
| `InvalidKey` | key empty after trim, longer than 191 bytes, whitespace, or disallowed characters | fix the key; keep it ASCII alphanumerics plus `-`, `_`, `.`, `:` |
| `InvalidName` | display name empty or longer than 255 bytes | shorten or trim the name |
| `DuplicateKey` | key already belongs to another row | choose a new key or load the existing row |
| `InvalidUnit` | base unit is not a standard `sawomatang` unit code | use a standard unit code such as `g`, `ml`, or `pcs` |
| `InvalidCurrency` | currency is not three ASCII uppercase letters | use a code such as `IDR` |
| `InvalidAmount` | price amount is negative | set a zero or positive amount |
| `InvalidWindow` | price window ends at or before it starts | set `ends_at` after `starts_at` |
| `MissingLedgerKey` | a `Stocked` product item has no ledger key | give the item a ledger key or use `Prepared` or `Service` |
| `LedgerKeyRequired` | an ingredient was created without a ledger key | pass a ledger key to `NewItem::ingredient` |
| `UnexpectedLedgerKey` | an item has a ledger key but its stock mode forbids one | remove the ledger key for `Prepared` and `Service` products |
| `WrongItemKind` | the item ID does not belong to a product | pass the ID of a product item |
| `ItemNotFound` | no item row with that ID | check the ID or key |
| `ProductNotFound` | no product row with that ID | check the ID or item |
| `VariantNotFound` | the variant ID does not belong to the product | pass a variant ID of the same product |
| `GroupNotFound` | no modifier group with that ID | check the ID or key |
| `ModifierNotFound` | no modifier row with that ID | check the ID |
| `PriceNotFound` | no active price matches the resolve request | set a matching price or relax the request |
| `InvalidSelectionRange` | the group selection range is invalid | satisfy `0 <= min <= max` and `max >= 1` |
| `Database` | the framework or database failed | inspect the inner error |

## Pitfalls

- Item keys are normalized (trim, lowercase, length and character limits) and the normalized value
  is the stored identity; lookups normalize the same way, so a malformed key in `find_item`
  returns `InvalidKey`, not `None`.
- Ingredient ledger keys are mandatory; `Stocked` product items need one; `Prepared` and `Service`
  product items must not have one.
- Base unit codes must be standard `sawomatang` units; unknown codes fail with `InvalidUnit`.
- Modifier `price_delta` may be negative; the currency must still be three ASCII uppercase letters.
- Price specificity is variant+outlet (3) > variant only (2) > outlet only (1) > general (0); equal
  specificity uses the latest `starts_at`, and a price only matches when its window covers the
  current time.
- `menu` skips products without an active item or a resolvable price; it does not error.
- `set_active` toggles only the `active` flag; inactive rows keep their history.
- Batch lookups are ordered by ID, not by the input order.
- `NanasError` has no HTTP status; a wrapper maps the variants to the statuses its API uses.
- The package adds no foreign key across packages; consumer tables get the nullable indexed
  reference column via the exported column helpers.
