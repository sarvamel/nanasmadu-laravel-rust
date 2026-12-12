use laravel::model::model;

/// A group of modifiers, such as `Milk` or `Extra Shot`.
#[model(table = "nanasmadu_modifier_groups")]
pub struct ModifierGroup {
    /// The primary key.
    pub id: i64,
    /// The stable key, unique across groups.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The fewest selections a customer must make.
    #[default]
    pub min_select: i64,
    /// The most selections a customer may make.
    #[default]
    pub max_select: i64,
    /// Whether a selection is required.
    #[default]
    pub required: bool,
    /// Whether the group can be used.
    #[default]
    pub active: bool,
}
