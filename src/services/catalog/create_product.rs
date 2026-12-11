use laravel::model::create;

use crate::error::{NanasError, NanasResult};
use crate::models::{Item, ItemKind, Product, StockMode};
use crate::support::{NewProduct, normalize_name, normalize_text};

use super::Catalog;

impl Catalog {
    /// Creates the sellable row for a product item and enforces the ledger-key
    /// rule for its stock mode.
    pub async fn create_product(&self, input: NewProduct) -> NanasResult<Product> {
        let item = Item::query()
            .filter(Item::id.eq(input.item_id))
            .first()
            .await?
            .ok_or_else(|| NanasError::ItemNotFound(input.item_id.to_string()))?;

        if item.kind != ItemKind::Product {
            return Err(NanasError::WrongItemKind {
                item_id: item.id,
                expected: "product".to_owned(),
            });
        }

        match input.stock_mode {
            StockMode::Stocked if item.ledger_key.is_none() => {
                return Err(NanasError::MissingLedgerKey { item_id: item.id });
            }
            StockMode::Prepared | StockMode::Service if item.ledger_key.is_some() => {
                return Err(NanasError::UnexpectedLedgerKey {
                    item_id: item.id,
                    mode: mode_label(input.stock_mode),
                });
            }
            _ => {}
        }

        if Product::query().filter(Product::item_id.eq(item.id)).exists().await? {
            return Err(NanasError::DuplicateKey { key: item.key });
        }

        let category = normalize_name(&input.category)?;
        let description = normalize_text("description", input.description.as_deref())?;

        Ok(create!(Product {
            item_id: item.id,
            category,
            description,
            stock_mode: input.stock_mode,
            taxable: input.taxable,
            service_chargeable: input.service_chargeable,
            active: input.active,
            ..
        })
        .await?)
    }
}

fn mode_label(mode: StockMode) -> String {
    match mode {
        StockMode::Prepared => "prepared",
        StockMode::Stocked => "stocked",
        StockMode::Service => "service",
    }
    .to_owned()
}
