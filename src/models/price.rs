use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Where an order is served.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    /// Eaten in the outlet.
    DineIn,
    /// Taken away.
    Takeaway,
    /// Delivered.
    Delivery,
}

/// A price for a product, optionally narrowed to a variant, outlet, and window.
#[model(table = "nanasmadu_prices")]
pub struct Price {
    /// The primary key.
    pub id: i64,
    /// The product the price applies to.
    pub product_id: i64,
    /// A specific variant, or `None` for every variant.
    pub variant_id: Option<i64>,
    /// A specific outlet, or `None` for every outlet.
    pub outlet_key: Option<String>,
    /// The sales channel.
    pub channel: Channel,
    /// The amount in minor units.
    pub amount: i64,
    /// The currency code.
    pub currency: String,
    /// When the price becomes valid.
    pub starts_at: Option<Timestamp>,
    /// When the price stops being valid.
    pub ends_at: Option<Timestamp>,
    /// When the price was created.
    pub created_at: Timestamp,
    /// When the price was last updated.
    pub updated_at: Timestamp,
}
