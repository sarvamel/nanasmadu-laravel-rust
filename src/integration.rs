//! The consumer integration surface for catalogue items and variants.

use laravel::db::schema::Blueprint;

/// The table that stores items.
pub const ITEM_TABLE: &str = "nanasmadu_items";
/// The reference column a consumer adds for an item.
pub const ITEM_COLUMN: &str = "item_id";
/// The table that stores variants.
pub const VARIANT_TABLE: &str = "nanasmadu_variants";
/// The reference column a consumer adds for a variant.
pub const VARIANT_COLUMN: &str = "variant_id";

/// A typed item identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(i64);

impl ItemId {
    /// Wraps a stored item ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<ItemId> for i64 {
    fn from(id: ItemId) -> Self {
        id.get()
    }
}

impl From<i64> for ItemId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A typed variant identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VariantId(i64);

impl VariantId {
    /// Wraps a stored variant ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<VariantId> for i64 {
    fn from(id: VariantId) -> Self {
        id.get()
    }
}

impl From<i64> for VariantId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to a catalogue item and, optionally, a variant.
pub trait HasCatalogItem {
    /// The item the model refers to, when one is set.
    fn item_id(&self) -> Option<ItemId>;

    /// The variant the model refers to, when one is set.
    fn variant_id(&self) -> Option<VariantId> {
        None
    }
}

/// Adds the indexed nullable item column to a consumer table.
pub fn item_column(table: &mut Blueprint) {
    table.big_integer(ITEM_COLUMN).nullable();
    table.index([ITEM_COLUMN]);
}

/// Adds the indexed nullable variant column to a consumer table.
pub fn variant_column(table: &mut Blueprint) {
    table.big_integer(VARIANT_COLUMN).nullable();
    table.index([VARIANT_COLUMN]);
}
