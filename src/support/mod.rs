mod catalog_target;
mod menu_entry;
mod new_item;
mod new_modifier;
mod new_modifier_group;
mod new_price;
mod new_product;
mod new_variant;

pub use catalog_target::CatalogTarget;
pub use menu_entry::MenuEntry;
pub use new_item::NewItem;
pub use new_modifier::NewModifier;
pub use new_modifier_group::NewModifierGroup;
pub use new_price::NewPrice;
pub use new_product::NewProduct;
pub use new_variant::NewVariant;

use dukupalembang_laravel::Currency;
use sawomatang_laravel::{UnitCode, UnitRegistry};

use crate::NanasError;

pub(crate) fn normalize_key(key: &str) -> Result<String, NanasError> {
    let key = key.trim().to_ascii_lowercase();
    if key.is_empty()
        || key.len() > 191
        || key.chars().any(char::is_whitespace)
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
    {
        return Err(NanasError::InvalidKey { key });
    }
    Ok(key)
}

pub(crate) fn normalize_name(name: &str) -> Result<String, NanasError> {
    let name = name.trim().to_owned();
    if name.is_empty() || name.len() > 255 {
        return Err(NanasError::InvalidName { name });
    }
    Ok(name)
}

pub(crate) fn normalize_text(field: &'static str, value: Option<&str>) -> Result<Option<String>, NanasError> {
    let _ = field;
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim().to_owned();
    if value.is_empty() {
        return Ok(None);
    }
    if value.len() > 4_000 {
        return Err(NanasError::InvalidName { name: value });
    }
    Ok(Some(value))
}

pub(crate) fn normalize_unit(unit: &str) -> Result<String, NanasError> {
    let code = UnitCode::new(unit).map_err(|_| NanasError::InvalidUnit { unit: unit.to_owned() })?;
    UnitRegistry::standard()
        .require(&code)
        .map_err(|_| NanasError::InvalidUnit { unit: unit.to_owned() })?;
    Ok(code.as_str().to_owned())
}

pub(crate) fn normalize_optional_key(key: Option<&str>) -> Result<Option<String>, NanasError> {
    match key {
        Some(key) => Ok(Some(normalize_key(key)?)),
        None => Ok(None),
    }
}

pub(crate) fn normalize_currency(currency: &str) -> Result<String, NanasError> {
    let currency = currency.trim().to_ascii_uppercase();
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(NanasError::InvalidCurrency { currency });
    }
    Ok(currency)
}

/// A currency object with the conventional exponent for common codes.
pub(crate) fn currency_from_code(currency: &str) -> Result<Currency, NanasError> {
    let currency = normalize_currency(currency)?;
    let exponent = match currency.as_str() {
        "IDR" | "JPY" | "KRW" | "VND" | "CLP" | "ISK" => 0,
        "KWD" | "BHD" | "OMR" | "JOD" | "TND" | "IQD" => 3,
        _ => 2,
    };

    Currency::new(currency.clone(), exponent).map_err(|_| NanasError::InvalidCurrency { currency })
}
