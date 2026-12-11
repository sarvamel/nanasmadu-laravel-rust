use laravel::model::create;

use crate::error::{NanasError, NanasResult};
use crate::models::ModifierGroup;
use crate::support::{NewModifierGroup, normalize_key, normalize_name};

use super::Catalog;

impl Catalog {
    /// Creates a modifier group.
    pub async fn create_modifier_group(&self, input: NewModifierGroup) -> NanasResult<ModifierGroup> {
        if input.min_select < 0 || input.max_select < 1 || input.min_select > input.max_select {
            return Err(NanasError::InvalidSelectionRange);
        }

        let key = normalize_key(&input.key)?;
        let name = normalize_name(&input.name)?;

        if ModifierGroup::query()
            .filter(ModifierGroup::key.eq(key.as_str()))
            .exists()
            .await?
        {
            return Err(NanasError::DuplicateKey { key });
        }

        Ok(create!(ModifierGroup {
            key,
            name,
            min_select: input.min_select,
            max_select: input.max_select,
            required: input.required,
            active: input.active,
        })
        .await?)
    }
}
