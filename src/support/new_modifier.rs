/// The values needed to add a modifier.
#[derive(Clone, Debug)]
pub struct NewModifier {
    /// The group the modifier belongs to.
    pub group_id: i64,
    /// The key, unique within the group.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The price change in minor units. It may be negative.
    pub price_delta: i64,
    /// The currency of the price change.
    pub currency: String,
    /// Whether the modifier starts active.
    pub active: bool,
}

impl NewModifier {
    /// A modifier with a price change.
    pub fn new(
        group_id: i64,
        key: impl Into<String>,
        name: impl Into<String>,
        price_delta: i64,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            group_id,
            key: key.into(),
            name: name.into(),
            price_delta,
            currency: currency.into(),
            active: true,
        }
    }

    /// Set whether the modifier starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}
