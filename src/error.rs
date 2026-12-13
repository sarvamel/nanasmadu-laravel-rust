/// A `Result` whose error is [`NanasError`].
pub type NanasResult<T> = Result<T, NanasError>;

/// Why a catalogue operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum NanasError {
    /// A key was empty, longer than 191 bytes, or contained whitespace.
    #[error("invalid key `{key}`")]
    InvalidKey {
        /// The rejected key.
        key: String,
    },
    /// A display name was empty or longer than 255 bytes.
    #[error("invalid name `{name}`")]
    InvalidName {
        /// The rejected name.
        name: String,
    },
    /// The key already belongs to another row.
    #[error("key `{key}` already exists")]
    DuplicateKey {
        /// The duplicate key.
        key: String,
    },
    /// A unit code is not one of the standard units.
    #[error("unknown base unit `{unit}`")]
    InvalidUnit {
        /// The rejected unit.
        unit: String,
    },
    /// A currency code was not three ASCII uppercase letters.
    #[error("invalid currency `{currency}`")]
    InvalidCurrency {
        /// The rejected code.
        currency: String,
    },
    /// A price or adjustment was outside its allowed range.
    #[error("invalid amount {amount}")]
    InvalidAmount {
        /// The rejected amount.
        amount: i64,
    },
    /// A price window ended before it started.
    #[error("a price window must end after it starts")]
    InvalidWindow,
    /// An item has no ledger key but its stock mode needs one.
    #[error("item {item_id} is stocked but has no ledger key")]
    MissingLedgerKey {
        /// The item ID.
        item_id: i64,
    },
    /// A new ingredient was created without a ledger key.
    #[error("{kind} item `{key}` needs a ledger key")]
    LedgerKeyRequired {
        /// The item kind.
        kind: String,
        /// The item key.
        key: String,
    },
    /// An item has a ledger key but its stock mode forbids one.
    #[error("item {item_id} uses stock mode {mode} and must not have a ledger key")]
    UnexpectedLedgerKey {
        /// The item ID.
        item_id: i64,
        /// The stock mode.
        mode: String,
    },
    /// An item was expected to be an ingredient or a product.
    #[error("item {item_id} is not a {expected}")]
    WrongItemKind {
        /// The item ID.
        item_id: i64,
        /// The expected kind.
        expected: String,
    },
    /// No item has this ID or key.
    #[error("item `{0}` does not exist")]
    ItemNotFound(String),
    /// No product has this ID.
    #[error("product {0} does not exist")]
    ProductNotFound(i64),
    /// No variant belongs to this product.
    #[error("variant {0} does not belong to the product")]
    VariantNotFound(i64),
    /// No modifier group has this ID or key.
    #[error("modifier group `{0}` does not exist")]
    GroupNotFound(String),
    /// No modifier has this ID.
    #[error("modifier {0} does not exist")]
    ModifierNotFound(i64),
    /// No active price matches the request.
    #[error("no price for product {0} at this outlet and channel")]
    PriceNotFound(i64),
    /// A modifier selection count was invalid.
    #[error("modifier selection needs 0 <= min <= max and max >= 1")]
    InvalidSelectionRange,
    /// The framework failed.
    #[error("the catalogue store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for NanasError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}
