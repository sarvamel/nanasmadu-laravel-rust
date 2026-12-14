# API

Public surface of `nanasmadu-laravel` 0.1.2 (`6a9411f`).

## Crate and provider

| Item | Value | Source |
| --- | --- | --- |
| Package | `nanasmadu-laravel` 0.1.2 | `Cargo.toml:1-3` |
| Library | `nanasmadu_laravel` | `Cargo.toml:22-24` |
| Provider | `NanasmaduServiceProvider` | `src/provider.rs:4-15` |
| Migrations | package `database/migrations` | `src/provider.rs:4-15` |
| Service | `Catalog` (stateless handle) | `src/services/catalog/mod.rs:15-24` |

## Public exports

From [`src/lib.rs:46-55`](../../../../src/lib.rs#L46-L55):

- Errors: `NanasError`, `NanasResult`
- Events: `ItemCreated`, `VariantCreated`
- Integration: `ItemId`, `VariantId`, `ModifierId`, `HasCatalogItem`, `HasCatalogModifier`,
  `ITEM_TABLE`, `ITEM_COLUMN`, `VARIANT_TABLE`, `VARIANT_COLUMN`, `MODIFIER_TABLE`, `MODIFIER_COLUMN`,
  `item_column`, `variant_column`, `modifier_column`
- Models: `Item`, `ItemKind`, `Product`, `StockMode`, `Variant`, `ModifierGroup`, `Modifier`, `Price`, `Channel`
- Input and support types: `NewItem`, `NewProduct`, `NewVariant`, `NewModifierGroup`, `NewModifier`,
  `NewPrice`, `CatalogTarget`, `MenuEntry`
- Provider: `NanasmaduServiceProvider`
- Service: `Catalog`

## Catalog operations

| Method | Signature | Notes |
| --- | --- | --- |
| `new` | `() -> Self` | stateless |
| `create_item` | `(&self, NewItem) -> NanasResult<Item>` | normalizes; ingredient requires ledger key; duplicates rejected |
| `create_product` | `(&self, NewProduct) -> NanasResult<Product>` | enforces ledger-key rule for stock mode; duplicate item rejected |
| `add_variant` | `(&self, NewVariant) -> NanasResult<Variant>` | key unique within product; dispatches `VariantCreated` after the write |
| `add_modifier` | `(&self, NewModifier) -> NanasResult<Modifier>` | key unique within group |
| `create_modifier_group` | `(&self, NewModifierGroup) -> NanasResult<ModifierGroup>` | selection range validated |
| `set_active` | `(&self, CatalogTarget, bool) -> NanasResult<()>` | toggles flag only |
| `find_item` | `(&self, key: &str) -> NanasResult<Option<Item>>` | normalizes the key; a malformed key returns `InvalidKey` |
| `find_item_by_id` | `(&self, id: ItemId) -> NanasResult<Option<Item>>` | |
| `item_for` | `(&self, owner: &impl HasCatalogItem) -> NanasResult<Option<Item>>` | resolves the item behind a consumer record |
| `find_product_by_item` | `(&self, item_id: i64) -> NanasResult<Option<Product>>` | |
| `find_variant_by_id` | `(&self, id: VariantId) -> NanasResult<Option<Variant>>` | |
| `variant_for` | `(&self, owner: &impl HasCatalogItem) -> NanasResult<Option<Variant>>` | resolves the variant behind a consumer record |
| `find_modifier_by_id` | `(&self, id: ModifierId) -> NanasResult<Option<Modifier>>` | |
| `modifier_for` | `(&self, owner: &impl HasCatalogModifier) -> NanasResult<Option<Modifier>>` | resolves the modifier behind a consumer record |
| `items_by_ids` | `(&self, ids: &[ItemId]) -> NanasResult<Vec<Item>>` | ordered by id |
| `variants_by_ids` | `(&self, ids: &[VariantId]) -> NanasResult<Vec<Variant>>` | ordered by id |
| `modifiers_by_ids` | `(&self, ids: &[ModifierId]) -> NanasResult<Vec<Modifier>>` | ordered by id |
| `variants` | `(&self, product_id: i64) -> NanasResult<Vec<Variant>>` | menu order (sort) |
| `modifiers` | `(&self, group_id: i64) -> NanasResult<Vec<Modifier>>` | ordered by name |
| `modifier_groups` | `(&self) -> NanasResult<Vec<ModifierGroup>>` | active groups, ordered by name |
| `prices` | `(&self, product_id: i64) -> NanasResult<Vec<Price>>` | newest window first |
| `resolve_price` | `(&self, product_id: i64, variant_id: Option<i64>, outlet_key: Option<&str>, channel: Channel) -> NanasResult<i64>` | most specific active price |
| `resolve_priced` | `(&self, product_id: i64, variant_id: Option<i64>, outlet_key: Option<&str>, channel: Channel) -> NanasResult<(i64, String)>` | returns amount and currency |
| `menu` | `(&self, outlet_key: Option<&str>, channel: Channel) -> NanasResult<Vec<MenuEntry>>` | grouped/sorted by category then item name |
