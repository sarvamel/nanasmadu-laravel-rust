//! Integration tests for the catalogue.

mod common;

use laravel::Application;

use nanasmadu_laravel::{
    Catalog, CatalogTarget, Channel, NanasError, NewItem, NewModifier, NewModifierGroup, NewPrice, NewProduct,
    NewVariant, StockMode,
};

fn catalog() -> Catalog {
    Catalog::new()
}

async fn seed_product(catalog: &Catalog, key: &str, mode: StockMode) -> nanasmadu_laravel::NanasResult<i64> {
    let item = catalog.create_item(NewItem::product(key, key, "pcs")).await?;
    let product = catalog.create_product(NewProduct::new(item.id, "Coffee", mode)).await?;

    Ok(product.id)
}

#[laravel::test(app = common::create)]
async fn creates_ingredients_and_products(_app: Application) -> laravel::Result<()> {
    let bean = catalog()
        .create_item(NewItem::ingredient("bean-arabica", "Arabica", "g", "stock:bean"))
        .await?;
    let cup = catalog().create_item(NewItem::product("cup", "Cup", "pcs")).await?;

    assert_eq!(bean.base_unit, "g");
    assert_eq!(bean.ledger_key.as_deref(), Some("stock:bean"));
    assert!(cup.ledger_key.is_none());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_an_ingredient_without_ledger_key(_app: Application) -> laravel::Result<()> {
    let item = catalog()
        .create_item(NewItem::product("no-key", "No Key", "pcs"))
        .await?;
    let mut ingredient = NewItem::ingredient("bean", "Bean", "g", "stock:bean");
    ingredient.key = "bean".to_owned();
    ingredient.ledger_key = None;

    assert!(item.ledger_key.is_none());
    assert!(matches!(
        catalog().create_item(ingredient).await.unwrap_err(),
        NanasError::LedgerKeyRequired { .. }
    ));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn stocked_products_need_a_ledger_key(_app: Application) -> laravel::Result<()> {
    let item = catalog()
        .create_item(NewItem::product("bottle", "Bottle", "pcs"))
        .await?;
    let error = catalog()
        .create_product(NewProduct::new(item.id, "Retail", StockMode::Stocked))
        .await
        .unwrap_err();

    assert!(matches!(error, NanasError::MissingLedgerKey { .. }));

    let stocked = catalog()
        .create_item(NewItem::product("bottle-stocked", "Bottle", "pcs").ledger_key("stock:bottle"))
        .await?;

    catalog()
        .create_product(NewProduct::new(stocked.id, "Retail", StockMode::Stocked))
        .await?;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn prepared_products_must_not_have_a_ledger_key(_app: Application) -> laravel::Result<()> {
    let item = catalog()
        .create_item(NewItem::product("latte", "Latte", "ml").ledger_key("stock:latte"))
        .await?;
    let error = catalog()
        .create_product(NewProduct::new(item.id, "Coffee", StockMode::Prepared))
        .await
        .unwrap_err();

    assert!(matches!(error, NanasError::UnexpectedLedgerKey { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn resolves_the_most_specific_price(_app: Application) -> laravel::Result<()> {
    let product = seed_product(&catalog(), "kopi-susu", StockMode::Prepared).await?;
    let variant = catalog()
        .add_variant(NewVariant::new(product, "large", "Large"))
        .await?;

    catalog()
        .set_price(NewPrice::new(product, Channel::DineIn, 20_000, "IDR"))
        .await?;
    catalog()
        .set_price(NewPrice::new(product, Channel::DineIn, 25_000, "IDR").variant(variant.id))
        .await?;
    catalog()
        .set_price(NewPrice::new(product, Channel::DineIn, 30_000, "IDR").outlet("outlet-a"))
        .await?;
    catalog()
        .set_price(
            NewPrice::new(product, Channel::DineIn, 35_000, "IDR")
                .variant(variant.id)
                .outlet("outlet-a"),
        )
        .await?;

    assert_eq!(
        catalog().resolve_price(product, None, None, Channel::DineIn).await?,
        20_000
    );
    assert_eq!(
        catalog()
            .resolve_price(product, None, Some("outlet-a"), Channel::DineIn)
            .await?,
        30_000
    );
    assert_eq!(
        catalog()
            .resolve_price(product, Some(variant.id), None, Channel::DineIn)
            .await?,
        25_000
    );
    assert_eq!(
        catalog()
            .resolve_price(product, Some(variant.id), Some("outlet-a"), Channel::DineIn)
            .await?,
        35_000
    );
    assert_eq!(
        catalog()
            .resolve_price(product, None, None, Channel::Takeaway)
            .await
            .unwrap_err()
            .to_string(),
        format!("no price for product {product} at this outlet and channel")
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn ignores_expired_and_future_prices(_app: Application) -> laravel::Result<()> {
    let product = seed_product(&catalog(), "teh", StockMode::Prepared).await?;
    let past = laravel::now()
        .checked_sub(std::time::Duration::from_secs(3_600))
        .unwrap();
    let future = laravel::now()
        .checked_add(std::time::Duration::from_secs(3_600))
        .unwrap();

    catalog()
        .set_price(NewPrice::new(product, Channel::DineIn, 10_000, "IDR").window(past, None))
        .await?;
    catalog()
        .set_price(NewPrice::new(product, Channel::Takeaway, 10_000, "IDR").window(future, None))
        .await?;

    assert_eq!(
        catalog().resolve_price(product, None, None, Channel::DineIn).await?,
        10_000
    );
    assert!(
        catalog()
            .resolve_price(product, None, None, Channel::Takeaway)
            .await
            .is_err()
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn builds_a_menu_with_prices(_app: Application) -> laravel::Result<()> {
    let coffee = seed_product(&catalog(), "kopi", StockMode::Prepared).await?;
    let tea = seed_product(&catalog(), "teh", StockMode::Prepared).await?;
    let _unpriced = seed_product(&catalog(), "air", StockMode::Service).await?;

    catalog()
        .set_price(NewPrice::new(coffee, Channel::DineIn, 22_000, "IDR"))
        .await?;
    catalog()
        .set_price(NewPrice::new(tea, Channel::DineIn, 18_000, "IDR"))
        .await?;

    let menu = catalog().menu(None, Channel::DineIn).await?;

    assert_eq!(menu.len(), 2);
    assert_eq!(menu[0].price.amount(), 22_000);
    assert_eq!(menu[0].price.currency().code(), "IDR");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn modifier_groups_validate_selection_ranges(_app: Application) -> laravel::Result<()> {
    assert!(matches!(
        catalog()
            .create_modifier_group(NewModifierGroup::new("milk", "Milk").selection(2, 1))
            .await
            .unwrap_err(),
        NanasError::InvalidSelectionRange
    ));

    let group = catalog()
        .create_modifier_group(NewModifierGroup::new("milk", "Milk").selection(0, 1).required(true))
        .await?;
    let oat = catalog()
        .add_modifier(NewModifier::new(group.id, "oat", "Oat", 5_000, "idr"))
        .await?;

    assert_eq!(oat.currency, "IDR");
    assert_eq!(catalog().modifiers(group.id).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_variant_from_another_product(_app: Application) -> laravel::Result<()> {
    let coffee = seed_product(&catalog(), "kopi", StockMode::Prepared).await?;
    let tea = seed_product(&catalog(), "teh", StockMode::Prepared).await?;
    let variant = catalog().add_variant(NewVariant::new(tea, "large", "Large")).await?;

    let error = catalog()
        .set_price(NewPrice::new(coffee, Channel::DineIn, 20_000, "IDR").variant(variant.id))
        .await
        .unwrap_err();

    assert!(matches!(error, NanasError::VariantNotFound(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivating_a_product_hides_it_from_the_menu(_app: Application) -> laravel::Result<()> {
    let coffee = seed_product(&catalog(), "kopi", StockMode::Prepared).await?;

    catalog()
        .set_price(NewPrice::new(coffee, Channel::DineIn, 22_000, "IDR"))
        .await?;

    assert_eq!(catalog().menu(None, Channel::DineIn).await?.len(), 1);

    catalog().set_active(CatalogTarget::Product(coffee), false).await?;

    assert!(catalog().menu(None, Channel::DineIn).await?.is_empty());

    catalog().set_active(CatalogTarget::Product(coffee), true).await?;

    assert_eq!(catalog().menu(None, Channel::DineIn).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivating_an_item_hides_its_product(_app: Application) -> laravel::Result<()> {
    let item = catalog().create_item(NewItem::product("kopi", "Kopi", "pcs")).await?;
    let product = catalog()
        .create_product(NewProduct::new(item.id, "Coffee", StockMode::Prepared))
        .await?;

    catalog()
        .set_price(NewPrice::new(product.id, Channel::DineIn, 22_000, "IDR"))
        .await?;
    catalog().set_active(CatalogTarget::Item(item.id), false).await?;

    assert!(catalog().menu(None, Channel::DineIn).await?.is_empty());

    assert!(!catalog().find_item("kopi").await?.expect("item").active);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivating_a_variant_and_a_modifier_keeps_them(_app: Application) -> laravel::Result<()> {
    let coffee = seed_product(&catalog(), "kopi", StockMode::Prepared).await?;
    let variant = catalog().add_variant(NewVariant::new(coffee, "large", "Large")).await?;
    let group = catalog()
        .create_modifier_group(NewModifierGroup::new("milk", "Milk"))
        .await?;
    let oat = catalog()
        .add_modifier(NewModifier::new(group.id, "oat", "Oat", 5_000, "IDR"))
        .await?;

    catalog().set_active(CatalogTarget::Variant(variant.id), false).await?;
    catalog().set_active(CatalogTarget::Modifier(oat.id), false).await?;

    assert!(!catalog().variants(coffee).await?[0].active);
    assert!(!catalog().modifiers(group.id).await?[0].active);

    catalog().set_active(CatalogTarget::Variant(variant.id), true).await?;
    catalog().set_active(CatalogTarget::Modifier(oat.id), true).await?;

    assert!(catalog().variants(coffee).await?[0].active);
    assert!(catalog().modifiers(group.id).await?[0].active);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivating_a_modifier_group_hides_it(_app: Application) -> laravel::Result<()> {
    let group = catalog()
        .create_modifier_group(NewModifierGroup::new("milk", "Milk"))
        .await?;

    assert_eq!(catalog().modifier_groups().await?.len(), 1);

    catalog()
        .set_active(CatalogTarget::ModifierGroup(group.id), false)
        .await?;

    assert!(catalog().modifier_groups().await?.is_empty());

    catalog()
        .set_active(CatalogTarget::ModifierGroup(group.id), true)
        .await?;

    assert_eq!(catalog().modifier_groups().await?.len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_an_activation_target_that_does_not_exist(_app: Application) -> laravel::Result<()> {
    assert!(matches!(
        catalog()
            .set_active(CatalogTarget::Product(9_999), false)
            .await
            .unwrap_err(),
        NanasError::ProductNotFound(9_999)
    ));
    assert!(matches!(
        catalog()
            .set_active(CatalogTarget::Variant(9_999), false)
            .await
            .unwrap_err(),
        NanasError::VariantNotFound(9_999)
    ));
    assert!(matches!(
        catalog()
            .set_active(CatalogTarget::Modifier(9_999), false)
            .await
            .unwrap_err(),
        NanasError::ModifierNotFound(9_999)
    ));
    assert!(matches!(
        catalog()
            .set_active(CatalogTarget::ModifierGroup(9_999), false)
            .await
            .unwrap_err(),
        NanasError::GroupNotFound(_)
    ));

    Ok(())
}
