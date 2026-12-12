use laravel::model::model;

/// One choice inside a modifier group.
#[model(table = "nanasmadu_modifiers")]
pub struct Modifier {
    /// The primary key.
    pub id: i64,
    /// The group this modifier belongs to.
    pub group_id: i64,
    /// The key, unique within the group.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The price change in minor units. It may be negative.
    pub price_delta: i64,
    /// The currency of the price change.
    pub currency: String,
    /// Whether the modifier can be selected.
    #[default]
    pub active: bool,
}
