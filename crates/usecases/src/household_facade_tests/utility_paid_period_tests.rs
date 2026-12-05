//! A utility payment knows which month it pays for: the money leaves on the
//! day it is paid (timestamp), the bill month is its period. Paid state,
//! «past months» and the trend follow the period; an old payment without one
//! still counts by its date.

use crate::Amount;
use crate::calendar::now_secs;
use crate::household::utilities::*;
use crate::model::planning::{UtilityItem, UtilityKind};
use crate::model::store::StoreKind;
use crate::model::transaction::Transaction;
use crate::service::Session;
use crate::service::test_support::*;
use crate::usecases::household::utilities as scenarios;
use kopek_model::{OpPeriod, PeriodKind};
use pretty_assertions::assert_eq;

struct Flat {
    id: String,
    bank: String,
    item: UtilityItem,
}

fn flat(vault: &mut Session) -> Flat {
    let id = store(vault, "Flat", StoreKind::Property, None);
    let bank = store(vault, "Bank", StoreKind::Bank, None);
    let draft = UtilityDraft {
        name: "Internet".into(),
        active: true,
        kind: UtilityKind::Static {
            amount: amount("700"),
        },
        currency: "rub".into(),
        property_id: id.clone(),
        store_id: Some(bank.clone()),
        category: "utilities".into(),
    };
    let item = scenarios::create_utility_item(vault, draft).unwrap();
    Flat { id, bank, item }
}

fn pay_november_on_the_fourth(vault: &mut Session, flat: &Flat) -> Vec<Transaction> {
    scenarios::pay_utility_bill(
        vault,
        PayUtilityBillInput {
            property_id: flat.id.clone(),
            period: "2026-11".into(),
            store_id: flat.bank.clone(),
            timestamp: Some("2026-12-04T12:00:00Z".into()),
            lines: vec![PayUtilityLine {
                item_id: flat.item.id.clone(),
                amount: amount("700"),
                reading: None,
                reading_day: None,
                zone_readings: Vec::new(),
                move_split: None,
            }],
        },
        "UTC",
    )
    .unwrap()
}

fn paid_in(vault: &Session, flat: &Flat, period: &str) -> Amount {
    utility_bill(&vault.books(), &flat.id, period, "UTC", now_secs())
        .unwrap()
        .lines[0]
        .paid
}

fn blank(period: &str) -> BackdateUtilityRow {
    BackdateUtilityRow {
        period: period.into(),
        ..BackdateUtilityRow::default()
    }
}

#[test]
fn paying_november_on_the_fourth_of_december_pays_november() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    let paid = pay_november_on_the_fourth(&mut vault, &flat);
    let meta = paid[0].meta();
    assert!(meta.timestamp.starts_with("2026-12-04"));
    assert_eq!(
        meta.period,
        Some(OpPeriod {
            kind: PeriodKind::Month,
            start: "2026-11-01".into(),
            end: "2026-11-30".into(),
        })
    );
    assert_eq!(paid_in(&vault, &flat, "2026-11"), amount("700"));
    assert_eq!(paid_in(&vault, &flat, "2026-12"), Amount::ZERO);
}

#[test]
fn a_backdate_over_october_and_november_skips_the_paid_november() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    pay_november_on_the_fourth(&mut vault, &flat);
    let done = scenarios::backdate_utility(
        &mut vault,
        BackdateUtilityInput {
            item_id: flat.item.id.clone(),
            rows: vec![blank("2026-10"), blank("2026-11")],
            readings_only: false,
            store_id: None,
        },
        "UTC",
    )
    .unwrap();
    assert_eq!(done.payments.len(), 1);
    let meta = done.payments[0].meta();
    assert!(meta.timestamp.starts_with("2026-10"));
    assert_eq!(meta.period.as_ref().unwrap().start, "2026-10-01");
    assert_eq!(meta.period.as_ref().unwrap().end, "2026-10-31");
}

#[test]
fn a_payment_without_a_period_still_counts_by_its_date() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    pay_november_on_the_fourth(&mut vault, &flat);
    for tx in &mut vault.doc.transactions {
        if let Transaction::Payment(payment) = tx {
            payment.meta.period = None;
        }
    }
    assert_eq!(paid_in(&vault, &flat, "2026-11"), Amount::ZERO);
    assert_eq!(paid_in(&vault, &flat, "2026-12"), amount("700"));
}

#[test]
fn the_trend_groups_the_payment_under_its_period() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    pay_november_on_the_fourth(&mut vault, &flat);
    let trend = meter_trend(&vault.books(), &flat.item.id, "UTC").unwrap();
    let november = trend.months.iter().find(|month| month.period == "2026-11");
    assert_eq!(november.map(|month| month.payments.len()), Some(1));
}
