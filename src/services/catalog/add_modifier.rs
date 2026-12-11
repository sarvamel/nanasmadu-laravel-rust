use laravel::model::create;

use crate::error::{NanasError, NanasResult};
use crate::models::{Modifier, ModifierGroup};
use crate::support::{NewModifier, normalize_currency, normalize_key, normalize_name};

use super::Catalog;

impl Catalog {
    /// Adds a modifier to a group.
    pub async fn add_modifier(&self, input: NewModifier) -> NanasResult<Modifier> {
        ModifierGroup::query()
            .filter(ModifierGroup::id.eq(input.group_id))
            .first()
            .await?
            .ok_or_else(|| NanasError::GroupNotFound(input.group_id.to_string()))?;

        let key = normalize_key(&input.key)?;
        let name = normalize_name(&input.name)?;
        let currency = normalize_currency(&input.currency)?;

        let duplicate = Modifier::query()
            .filter(Modifier::group_id.eq(input.group_id))
            .filter(Modifier::key.eq(key.as_str()))
            .exists()
            .await?;

        if duplicate {
            return Err(NanasError::DuplicateKey { key });
        }

        Ok(create!(Modifier {
            group_id: input.group_id,
            key,
            name,
            price_delta: input.price_delta,
            currency,
            active: input.active,
        })
        .await?)
    }
}
