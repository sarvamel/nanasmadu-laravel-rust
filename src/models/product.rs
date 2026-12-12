use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// How a product's stock is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockMode {
    /// Made to order from a recipe; it has no balance of its own.
    Prepared,
    /// Sold from stock and therefore has a ledger key.
    Stocked,
    /// Not stocked, such as a service or a delivery fee.
    Service,
}

/// The sellable side of a product item.
#[model(table = "nanasmadu_products")]
pub struct Product {
    /// The primary key.
    pub id: i64,
    /// The item this product wraps. Unique.
    pub item_id: i64,
    /// The menu category.
    pub category: String,
    /// A longer description.
    pub description: Option<String>,
    /// How the product's stock is kept.
    pub stock_mode: StockMode,
    /// Whether tax applies.
    #[default]
    pub taxable: bool,
    /// Whether the service charge applies.
    #[default]
    pub service_chargeable: bool,
    /// Whether the product can be sold.
    #[default]
    pub active: bool,
    /// When the product was created.
    pub created_at: Timestamp,
    /// When the product was last updated.
    pub updated_at: Timestamp,
}
