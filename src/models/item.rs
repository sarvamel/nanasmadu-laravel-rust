use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// What an item is used for in the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// A material consumed by recipes or purchases.
    Ingredient,
    /// Something sold to a customer.
    Product,
}

/// An item in the master catalogue.
///
/// The key is stable and is used in ledger keys. An ingredient always has a
/// ledger key. A product's ledger key depends on its stock mode and is checked
/// when the product row is created.
#[model(table = "nanasmadu_items")]
pub struct Item {
    /// The primary key.
    pub id: i64,
    /// The stable key, unique across items.
    pub key: String,
    /// The display name.
    pub name: String,
    /// Whether the item is an ingredient or a product.
    pub kind: ItemKind,
    /// The base unit code from `sawomatang`.
    pub base_unit: String,
    /// The opaque ledger item key, when the item holds stock.
    pub ledger_key: Option<String>,
    /// Whether the item can be used in new documents.
    #[default]
    pub active: bool,
    /// When the item was created.
    pub created_at: Timestamp,
    /// When the item was last updated.
    pub updated_at: Timestamp,
}
