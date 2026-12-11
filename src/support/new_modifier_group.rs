/// The values needed to create a modifier group.
#[derive(Clone, Debug)]
pub struct NewModifierGroup {
    /// The stable key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The fewest selections.
    pub min_select: i64,
    /// The most selections.
    pub max_select: i64,
    /// Whether a selection is required.
    pub required: bool,
    /// Whether the group starts active.
    pub active: bool,
}

impl NewModifierGroup {
    /// A group that allows zero or one selection.
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            min_select: 0,
            max_select: 1,
            required: false,
            active: true,
        }
    }

    /// Set the minimum and maximum selections.
    pub fn selection(mut self, min_select: i64, max_select: i64) -> Self {
        self.min_select = min_select;
        self.max_select = max_select;
        self
    }

    /// Set whether a selection is required.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set whether the group starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}
