# Usage

`Catalog` is the entry point. It is a stateless handle; construct it with `Catalog::new()` and
reuse it.

## Creating items

`NewItem::ingredient` requires a ledger key; `NewItem::product` leaves the ledger key unset and
the product row enforces the rule for the stock mode.

```rust
use nanasmadu_laravel::{Catalog, NewItem};

let catalog = Catalog::new();

let bean = catalog
    .create_item(NewItem::ingredient("bean-arabica", "Arabica", "g", "stock:bean"))
    .await?;

let drink = catalog
    .create_item(NewItem::product("kopi-susu", "Kopi Susu", "ml"))
    .await?;
```

Item keys are normalized: trimmed, lowercased, at most 191 bytes, and only ASCII alphanumerics
plus `-`, `_`, `.`, and `:`. Names are trimmed and at most 255 bytes. Base unit codes must be
standard `sawomatang` unit codes (`mg`, `g`, `kg`, `ml`, `l`, `pcs`, `s`, `min`, `h`, `mm`,
`cm`, `m`). Duplicate item keys are rejected.

## Creating products

```rust
use nanasmadu_laravel::{Catalog, NewProduct, StockMode};

let product = catalog
    .create_product(NewProduct::new(drink.id, "Coffee", StockMode::Prepared))
    .await?;
```

The product row references its item. The ledger key rule follows the stock mode:

- `Stocked` requires the item to have a ledger key; otherwise `NanasError::MissingLedgerKey`.
- `Prepared` and `Service` reject an item that has a ledger key; otherwise
  `NanasError::UnexpectedLedgerKey`.

A product item without a product row is rejected: `create_product` looks up the item by ID and
requires it to be a product.

## Variants

```rust
use nanasmadu_laravel::{Catalog, NewVariant};

let large = catalog
    .add_variant(NewVariant::new(product.id, "large", "Large").sort(1))
    .await?;
```

Variant keys are unique within the product. `sort` sets the menu order; the default is 0.

## Modifier groups and modifiers

```rust
use nanasmadu_laravel::{Catalog, NewModifier, NewModifierGroup};

let group = catalog
    .create_modifier_group(
        NewModifierGroup::new("milk", "Milk").selection(0, 1).required(true),
    )
    .await?;

let oat = catalog
    .add_modifier(NewModifier::new(group.id, "oat", "Oat", 5_000, "IDR"))
    .await?;
```

A group must satisfy `0 <= min_select <= max_select` and `max_select >= 1`; otherwise
`NanasError::InvalidSelectionRange`. Modifier keys are unique within the group. `price_delta`
may be negative; the currency must be three ASCII uppercase letters.

## Prices

```rust
use nanasmadu_laravel::{Catalog, Channel, NewPrice};

catalog
    .set_price(NewPrice::new(product.id, Channel::DineIn, 20_000, "IDR"))
    .await?;

let large_price = catalog
    .set_price(
        NewPrice::new(product.id, Channel::DineIn, 25_000, "IDR")
            .variant(large.id),
    )
    .await?;

let outlet_price = catalog
    .set_price(
        NewPrice::new(product.id, Channel::DineIn, 30_000, "IDR")
            .outlet("outlet-a"),
    )
    .await?;
```

`NewPrice` supports `.variant(variant_id)`, `.outlet(outlet_key)`, and `.window(starts_at, ends_at)`.
The amount must be zero or more; the window must end after it starts; a variant must belong to the
product.

`resolve_price` returns the amount in minor units; `resolve_priced` returns the amount and the
currency code.

```rust
let (amount, currency) = catalog
    .resolve_priced(product.id, Some(large.id), Some("outlet-a"), Channel::DineIn)
    .await?;

let amount = catalog
    .resolve_price(product.id, None, None, Channel::DineIn)
    .await?;
```

Specificity: variant+outlet (3) > variant only (2) > outlet only (1) > general (0). A price only
matches when its channel is the request channel and its window covers the current time. Equal
specificity uses the latest `starts_at`. When nothing matches, the error is
`NanasError::PriceNotFound`.

## Menu

```rust
let menu = catalog.menu(Some("outlet-a"), Channel::DineIn).await?;

for entry in &menu {
    println!("{} {} {}", entry.product.category, entry.item.name, entry.price);
}
```

Only active products with an active item and a resolvable price appear. Entries are sorted by
category, then item name. Each entry carries the product, the item, and the resolved price as a
`dukupalembang` `Money`.

## Activating rows

```rust
use nanasmadu_laravel::CatalogTarget;

catalog.set_active(CatalogTarget::Product(product.id), false).await?;
catalog.set_active(CatalogTarget::Item(drink.id), true).await?;
```

Targets: `CatalogTarget::Item(i64)`, `CatalogTarget::Product(i64)`, `CatalogTarget::Variant(i64)`,
`CatalogTarget::Modifier(i64)`, and `CatalogTarget::ModifierGroup(i64)`. Only the `active` flag
changes; history is kept.

## Lookups

```rust
let item = catalog.find_item("kopi-susu").await?; // Option<Item>
let item = catalog.find_item_by_id(ItemId::new(7)).await?; // Option<Item>
let item = catalog.item_for(&order_line).await?; // Option<Item> via HasCatalogItem
let product = catalog.find_product_by_item(drink.id).await?; // Option<Product>
let variant = catalog.find_variant_by_id(VariantId::new(3)).await?; // Option<Variant>
let variant = catalog.variant_for(&order_line).await?; // Option<Variant> via HasCatalogItem
let modifier = catalog.find_modifier_by_id(ModifierId::new(5)).await?; // Option<Modifier>
let modifier = catalog.modifier_for(&order_line).await?; // Option<Modifier> via HasCatalogModifier
```

List operations:

- `variants(product_id)` returns the product's variants ordered by `sort`.
- `modifiers(group_id)` returns the group's modifiers ordered by name.
- `modifier_groups()` returns active groups ordered by name.
- `prices(product_id)` returns the product's price rows ordered by `starts_at` descending.
- `items_by_ids`, `variants_by_ids`, and `modifiers_by_ids` load several rows in one query;
  each batch is ordered by ID.

## Consumer integration

A consumer model can store catalogue IDs and implement the traits:

```rust
use nanasmadu_laravel::{HasCatalogItem, HasCatalogModifier, ItemId, ModifierId, VariantId};

struct OrderLine {
    item_id: Option<i64>,
    variant_id: Option<i64>,
    modifier_id: Option<i64>,
}

impl HasCatalogItem for OrderLine {
    fn item_id(&self) -> Option<ItemId> { self.item_id.map(ItemId::new) }
    fn variant_id(&self) -> Option<VariantId> { self.variant_id.map(VariantId::new) }
}

impl HasCatalogModifier for OrderLine {
    fn modifier_id(&self) -> Option<ModifierId> { self.modifier_id.map(ModifierId::new) }
}

let item = catalog.item_for(&line).await?;
let variant = catalog.variant_for(&line).await?;
let modifier = catalog.modifier_for(&line).await?;
```

The package exports the typed IDs, the traits, the table and column constants, and the migration
fragments:

- `ITEM_TABLE`, `ITEM_COLUMN`, `item_column`
- `VARIANT_TABLE`, `VARIANT_COLUMN`, `variant_column`
- `MODIFIER_TABLE`, `MODIFIER_COLUMN`, `modifier_column`

The package never adds a foreign key across packages; the consumer adds the nullable indexed
column to its own table.

## Events

`create_item` dispatches `ItemCreated { item_id }` after the item write, and `add_variant` dispatches
`VariantCreated { variant_id, product_id }` after the variant write.

## Next

- [Errors](errors.md) for the error variants.
- [Architecture](architecture.md) for the module layout.
