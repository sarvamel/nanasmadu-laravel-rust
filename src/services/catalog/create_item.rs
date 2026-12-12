use laravel::model::create;

use crate::error::{NanasError, NanasResult};
use crate::events::ItemCreated;
use crate::models::{Item, ItemKind};
use crate::support::{NewItem, normalize_key, normalize_name, normalize_optional_key, normalize_unit};

use super::Catalog;

impl Catalog {
    /// Creates an item. Ingredient keys must include a ledger key.
    pub async fn create_item(&self, input: NewItem) -> NanasResult<Item> {
        let key = normalize_key(&input.key)?;
        let name = normalize_name(&input.name)?;
        let base_unit = normalize_unit(&input.base_unit)?;
        let ledger_key = normalize_optional_key(input.ledger_key.as_deref())?;

        if input.kind == ItemKind::Ingredient && ledger_key.is_none() {
            return Err(NanasError::LedgerKeyRequired {
                kind: "ingredient".to_owned(),
                key,
            });
        }

        if Item::query().filter(Item::key.eq(key.as_str())).exists().await? {
            return Err(NanasError::DuplicateKey { key });
        }

        let item = create!(Item {
            key,
            name,
            kind: input.kind,
            base_unit,
            ledger_key,
            active: input.active,
            ..
        })
        .await?;

        ItemCreated { item_id: item.id }.dispatch().await?;

        Ok(item)
    }
}
