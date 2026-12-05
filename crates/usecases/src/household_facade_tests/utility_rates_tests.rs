//! Q93: a utility's price has a history. A bill for a month uses the price in
//! force then; an edit «from March» keeps February's bill; booked payments are
//! never rewritten by an edit.

use crate::Amount;
use crate::calendar::now_secs;
use crate::household::utilities::*;
use crate::model::planning::{UtilityItem, UtilityKind, UtilityRate};
use crate::model::store::StoreKind;
use crate::model::transaction::Transaction;
use crate::service::Session;
use crate::service::test_support::*;
use crate::usecases::household::utilities as scenarios;
use pretty_assertions::assert_eq;

fn meter_kind(tariff: &str) -> UtilityKind {
    UtilityKind::Metered {
        unit: "kWh".into(),
        tariff: amount(tariff),
        formula: None,
        zones: Vec::new(),
    }
}

fn draft(property_id: &str, kind: UtilityKind) -> UtilityDraft {
    UtilityDraft {
        name: "Electricity".into(),
        active: true,
        kind,
        currency: "rub".into(),
        property_id: property_id.into(),
        store_id: None,
        category: "utilities".into(),
    }
}

/// A meter at tariff 6 read Jan 1000, Feb 1100, Mar 1250, Apr 1300.
fn read_meter(vault: &mut Session) -> (String, UtilityItem) {
    let flat = store(vault, "Flat", StoreKind::Property, None);
    let item = scenarios::create_utility_item(vault, draft(&flat, meter_kind("6"))).unwrap();
    for (value, period) in [
        ("1000", "2026-01"),
        ("1100", "2026-02"),
        ("1250", "2026-03"),
        ("1300", "2026-04"),
    ] {
        scenarios::add_meter_reading(vault, &item.id, amount(value), period, None, None).unwrap();
    }
    (flat, item)
}

fn month_amount(vault: &Session, item_id: &str, period: &str) -> Amount {
    meter_trend(&vault.books(), item_id, "UTC")
        .unwrap()
        .months
        .into_iter()
        .find(|month| month.period == period)
        .map(|month| month.amount)
        .unwrap()
}

/// An edit «from March» keeps February's bill.
#[test]
fn a_bill_uses_the_tariff_in_force_in_its_month() {
    let (_dir, mut vault) = empty_vault();
    let (flat, item) = read_meter(&mut vault);
    let updated = scenarios::update_utility_item_from(
        &mut vault,
        &item.id,
        draft(&flat, meter_kind("7")),
        Some("2026-03"),
    )
    .unwrap();
    assert_eq!(
        updated.rates,
        vec![
            UtilityRate {
                from: String::new(),
                tariff: Some(amount("6")),
                formula: None,
                amount: None,
            },
            UtilityRate {
                from: "2026-03".into(),
                tariff: Some(amount("7")),
                formula: None,
                amount: None,
            },
        ]
    );
    // February: 100 × 6; March: 150 × 7; April: 50 × 7.
    assert_eq!(month_amount(&vault, &item.id, "2026-02"), amount("600"));
    assert_eq!(month_amount(&vault, &item.id, "2026-03"), amount("1050"));
    assert_eq!(month_amount(&vault, &item.id, "2026-04"), amount("350"));
    let feb =
        utility_payment_draft(&vault.books(), &item.id, "2026-02", "UTC", now_secs()).unwrap();
    let Transaction::Payment(payment) = feb.transaction else {
        panic!("a payment");
    };
    assert_eq!(payment.amount, amount("600"));
}

#[test]
fn an_edit_without_a_month_corrects_the_current_price() {
    let (_dir, mut vault) = empty_vault();
    let (flat, item) = read_meter(&mut vault);
    scenarios::update_utility_item_from(
        &mut vault,
        &item.id,
        draft(&flat, meter_kind("7")),
        Some("2026-03"),
    )
    .unwrap();
    let corrected = scenarios::update_utility_item_from(
        &mut vault,
        &item.id,
        draft(&flat, meter_kind("8")),
        None,
    )
    .unwrap();
    assert_eq!(corrected.rates.len(), 2);
    assert_eq!(corrected.rates[1].tariff, Some(amount("8")));
    assert_eq!(month_amount(&vault, &item.id, "2026-02"), amount("600"));
    assert_eq!(month_amount(&vault, &item.id, "2026-04"), amount("400"));
}

#[test]
fn an_older_item_without_history_is_priced_as_before() {
    let (_dir, mut vault) = empty_vault();
    let (flat, item) = read_meter(&mut vault);
    let same = scenarios::update_utility_item(&mut vault, &item.id, draft(&flat, meter_kind("7")))
        .unwrap();
    assert!(same.rates.is_empty());
    assert_eq!(month_amount(&vault, &item.id, "2026-02"), amount("700"));
}

#[test]
fn an_edit_never_rewrites_booked_payments() {
    let (_dir, mut vault) = empty_vault();
    let (flat, item) = read_meter(&mut vault);
    let bank = store(&mut vault, "Bank", StoreKind::Bank, None);
    scenarios::pay_utility_bill(
        &mut vault,
        PayUtilityBillInput {
            property_id: flat.clone(),
            period: "2026-02".into(),
            store_id: bank,
            timestamp: Some("2026-02-20T12:00:00Z".into()),
            lines: vec![PayUtilityLine {
                item_id: item.id.clone(),
                amount: amount("600"),
                reading: None,
                reading_day: None,
                zone_readings: Vec::new(),
                move_split: None,
            }],
        },
        "UTC",
    )
    .unwrap();
    let before = vault.doc.transactions.clone();
    scenarios::update_utility_item_from(
        &mut vault,
        &item.id,
        draft(&flat, meter_kind("9")),
        Some("2026-01"),
    )
    .unwrap();
    assert_eq!(vault.doc.transactions, before);
}

#[test]
fn a_fixed_amount_changes_from_its_month() {
    let (_dir, mut vault) = empty_vault();
    let flat = store(&mut vault, "Flat", StoreKind::Property, None);
    let fixed = |value: &str| UtilityKind::Static {
        amount: amount(value),
    };
    let item = scenarios::create_utility_item(&mut vault, draft(&flat, fixed("100"))).unwrap();
    scenarios::update_utility_item_from(
        &mut vault,
        &item.id,
        draft(&flat, fixed("120")),
        Some("2026-05"),
    )
    .unwrap();
    let priced = |period: &str| {
        let draft =
            utility_payment_draft(&vault.books(), &item.id, period, "UTC", now_secs()).unwrap();
        let Transaction::Payment(payment) = draft.transaction else {
            panic!("a payment");
        };
        payment.amount
    };
    assert_eq!(priced("2026-04"), amount("100"));
    assert_eq!(priced("2026-05"), amount("120"));
}

#[test]
fn the_history_survives_json_and_messagepack_and_old_items_read_without_it() {
    let (_dir, mut vault) = empty_vault();
    let (flat, item) = read_meter(&mut vault);
    let updated = scenarios::update_utility_item_from(
        &mut vault,
        &item.id,
        draft(&flat, meter_kind("7")),
        Some("2026-03"),
    )
    .unwrap();
    let json = serde_json::to_string(&updated).unwrap();
    assert_eq!(serde_json::from_str::<UtilityItem>(&json).unwrap(), updated);
    let packed = rmp_serde::to_vec_named(&updated).unwrap();
    assert_eq!(
        rmp_serde::from_slice::<UtilityItem>(&packed).unwrap(),
        updated
    );
    let old = serde_json::json!({
        "id": "i", "name": "Gas", "active": true, "kind": { "static": { "amount": "10" } },
        "currency": "rub", "property_id": "flat", "store_id": null, "category": "utilities",
    });
    let read: UtilityItem = serde_json::from_value(old.clone()).unwrap();
    assert!(read.rates.is_empty());
    let packed = rmp_serde::to_vec_named(&old).unwrap();
    assert_eq!(rmp_serde::from_slice::<UtilityItem>(&packed).unwrap(), read);
    assert!(!serde_json::to_string(&read).unwrap().contains("rates"));
}
