//! A move inside a month's utility bill (restart readings, the split bill) and the home's
//! company: the property's own contact, the month's bill without rent.

use crate::household::contacts::ContactDraft;
use crate::household::utilities::*;
use crate::model::planning::{MeterReading, UtilityItem, UtilityKind};
use crate::model::store::StoreKind;
use crate::model::transaction::Transaction;
use crate::service::test_support::*;
use crate::service::{Session, StoreExtras};
use crate::usecases::household::utilities as scenario;
use pretty_assertions::assert_eq;

struct Flat {
    id: String,
    card: String,
    meter: UtilityItem,
}

fn rent_kind(contact_id: Option<String>) -> UtilityKind {
    UtilityKind::Housing {
        amount: amount("18000"),
        deposit: None,
        due_day: 1,
        automation_id: None,
        contract_from: None,
        contract_to: None,
        remind_days: 30,
        contact_id,
    }
}

fn utility(vault: &mut Session, flat: &str, name: &str, kind: UtilityKind) -> UtilityItem {
    scenario::create_utility_item(
        vault,
        UtilityDraft {
            name: name.into(),
            active: true,
            kind,
            currency: "rub".into(),
            property_id: flat.into(),
            store_id: None,
            category: "utilities".into(),
        },
    )
    .unwrap()
}

fn flat(vault: &mut Session) -> Flat {
    let id = store(vault, "Flat", StoreKind::Property, None);
    let card = store(vault, "Card", StoreKind::Bank, None);
    let meter = utility(
        vault,
        &id,
        "Electricity",
        UtilityKind::Metered {
            unit: "kWh".into(),
            tariff: amount("5"),
            formula: None,
            zones: Vec::new(),
        },
    );
    Flat { id, card, meter }
}

fn read(vault: &mut Session, flat: &Flat, value: &str, period: &str, day: Option<u8>) {
    scenario::add_meter_reading(vault, &flat.meter.id, amount(value), period, day, None).unwrap();
}

fn line(
    flat: &Flat,
    amount_text: &str,
    reading: &str,
    split: Option<MoveSplitInput>,
) -> PayUtilityLine {
    PayUtilityLine {
        item_id: flat.meter.id.clone(),
        amount: amount(amount_text),
        reading: Some(amount(reading)),
        reading_day: None,
        zone_readings: Vec::new(),
        move_split: split,
    }
}

fn pay(
    vault: &mut Session,
    flat: &Flat,
    period: &str,
    lines: Vec<PayUtilityLine>,
) -> Result<Vec<Transaction>, crate::error::Error> {
    scenario::pay_utility_bill(
        vault,
        PayUtilityBillInput {
            property_id: flat.id.clone(),
            period: period.into(),
            store_id: flat.card.clone(),
            timestamp: Some(format!("{period}-28T12:00:00Z")),
            lines,
        },
        "UTC",
    )
}

fn split(day: u8, out: &str, restart_at: &str) -> Option<MoveSplitInput> {
    Some(MoveSplitInput {
        day,
        out_reading: amount(out),
        in_reading: amount(restart_at),
    })
}

fn two_readings(vault: &mut Session, flat: &Flat) {
    read(vault, flat, "100", "2026-10", Some(1));
    read(vault, flat, "150", "2026-10", Some(14));
    scenario::add_meter_reading(
        vault,
        &flat.meter.id,
        amount("20"),
        "2026-10",
        Some(15),
        None,
    )
    .expect_err("a plain reading below an earlier one is still refused");
}

fn stored_restart(vault: &mut Session, flat: &Flat) {
    vault.doc.meter_readings.push(MeterReading {
        id: "restart".into(),
        item_id: flat.meter.id.clone(),
        value: amount("20"),
        period: "2026-10".into(),
        recorded_at: "2026-10-15T00:00:00Z".into(),
        day: Some(15),
        zone: None,
        restart: true,
    });
    read(vault, flat, "60", "2026-10", None);
}

#[test]
fn a_restart_reading_below_an_earlier_one_is_accepted() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    two_readings(&mut vault, &flat);
    let doc = &vault.doc;
    let input = ReadingInput {
        item_id: &flat.meter.id,
        value: amount("20"),
        period: "2026-10",
        day: Some(15),
        zone: None,
        restart: true,
    };
    let reading =
        plan_add_reading(doc, input, &|_, _, _| "r".into(), "2026-10-15T00:00:00Z").unwrap();
    assert!(reading.restart);
    let plain = ReadingInput {
        restart: false,
        ..input
    };
    assert!(plan_add_reading(doc, plain, &|_, _, _| "r".into(), "now").is_err());
}

#[test]
fn a_month_with_a_restart_sums_its_segments() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    read(&mut vault, &flat, "100", "2026-10", Some(1));
    read(&mut vault, &flat, "150", "2026-10", Some(14));
    stored_restart(&mut vault, &flat);
    let months = monthly_readings(&vault.doc, &flat.meter.id);
    let october = &months["2026-10"];
    assert_eq!(
        october.start.map(|start| october.end - start),
        Some(amount("90"))
    );
    assert_eq!(october.end, amount("60"));
    assert_eq!(
        october.split,
        Some(MeterSplit {
            out: amount("50"),
            restart: amount("40"),
            was: amount("100"),
            out_reading: amount("150"),
            in_reading: amount("20"),
        })
    );
    assert!(out_of_order_ids(&readings_of(&vault.doc.meter_readings, &flat.meter.id)).is_empty());
}

#[test]
fn the_next_month_starts_from_the_last_reading() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    read(&mut vault, &flat, "100", "2026-10", Some(1));
    read(&mut vault, &flat, "150", "2026-10", Some(14));
    stored_restart(&mut vault, &flat);
    read(&mut vault, &flat, "75", "2026-11", None);
    let november = &monthly_readings(&vault.doc, &flat.meter.id)["2026-11"];
    assert_eq!(
        november.start.map(|start| november.end - start),
        Some(amount("15"))
    );
    assert_eq!(november.split, None);
}

#[test]
fn paying_with_a_move_writes_three_readings_and_one_summed_payment() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    read(&mut vault, &flat, "100", "2026-10", Some(1));
    // (150 - 100) + (60 - 20) = 90 kWh at 5.
    let paid = pay(
        &mut vault,
        &flat,
        "2026-10",
        vec![line(&flat, "450", "60", split(15, "150", "20"))],
    )
    .unwrap();
    assert_eq!(paid.len(), 1);
    let Transaction::Payment(payment) = &paid[0] else {
        panic!("not a payment")
    };
    assert_eq!(payment.amount, amount("450"));
    let readings = readings_of(&vault.doc.meter_readings, &flat.meter.id);
    let seen: Vec<(String, Option<u8>, bool)> = readings
        .iter()
        .map(|reading| (reading.value.to_string(), reading.day, reading.restart))
        .collect();
    assert_eq!(
        seen,
        [
            ("100".to_string(), Some(1), false),
            ("150".to_string(), Some(14), false),
            ("20".to_string(), Some(15), true),
            ("60".to_string(), Some(31), false),
        ]
    );
    let bill = utility_bill(&vault.books(), &flat.id, "2026-10", "UTC", 0).unwrap();
    let meter = bill
        .lines
        .iter()
        .find(|line| line.item.id == flat.meter.id)
        .unwrap();
    assert_eq!(
        meter.split,
        Some(MeterSplit {
            out: amount("50"),
            restart: amount("40"),
            was: amount("100"),
            out_reading: amount("150"),
            in_reading: amount("20"),
        })
    );
    assert_eq!(meter.consumption, Some(amount("90")));
}

#[test]
fn a_move_day_outside_the_month_is_refused() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    read(&mut vault, &flat, "100", "2026-10", Some(1));
    for day in [1, 32] {
        let result = pay(
            &mut vault,
            &flat,
            "2026-10",
            vec![line(&flat, "450", "60", split(day, "150", "20"))],
        );
        assert!(
            matches!(result, Err(crate::error::Error::InvalidInput(_))),
            "day {day}"
        );
    }
    assert_eq!(
        readings_of(&vault.doc.meter_readings, &flat.meter.id).len(),
        1
    );
}

#[test]
fn the_preview_prices_the_summed_consumption() {
    let preview = preview_utility_formula(&UtilityFormulaInput {
        tariff: amount("5"),
        formula: None,
        zones: Vec::new(),
        readings: vec![FormulaZoneReading {
            zone: None,
            previous: amount("100"),
            current: amount("60"),
        }],
        days: None,
        move_split: split(15, "150", "20"),
    });
    assert_eq!(preview.consumption, Some(amount("90")));
    assert_eq!(preview.amount, Some(amount("450")));
}

#[test]
fn a_reading_from_an_older_vault_has_no_restart() {
    let old = serde_json::json!({
        "id": "r", "item_id": "i", "value": "10", "period": "2026-01",
        "recorded_at": "2026-01-31T00:00:00Z",
    });
    let reading: MeterReading = serde_json::from_value(old).unwrap();
    assert!(!reading.restart);
    let written = serde_json::to_value(&reading).unwrap();
    assert!(written.get("restart").is_none());
    let line: PayUtilityLine = serde_json::from_value(
        serde_json::json!({ "item_id": "i", "amount": "1", "reading": null }),
    )
    .unwrap();
    assert_eq!(line.move_split, None);
}

fn company(vault: &mut Session, name: &str) -> String {
    scenario_contact(vault, name)
}

fn scenario_contact(vault: &mut Session, name: &str) -> String {
    crate::usecases::household::contacts::create_contact(
        vault,
        ContactDraft {
            name: name.into(),
            ..ContactDraft::default()
        },
    )
    .unwrap()
    .id
}

fn link_home(vault: &mut Session, flat: &Flat, contact: &str) {
    crate::usecases::money::stores::update_store(
        vault,
        &flat.id,
        "Flat",
        "",
        "",
        StoreExtras {
            contact_id: Some(contact.into()),
            ..StoreExtras::default()
        },
    )
    .unwrap();
}

#[test]
fn the_property_company_wins_over_the_rent_company() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    let landlord = company(&mut vault, "Landlord");
    let energy = company(&mut vault, "Energy");
    utility(
        &mut vault,
        &flat.id,
        "Rent",
        rent_kind(Some(energy.clone())),
    );
    assert_eq!(
        payee_of(&vault.doc, &flat.id),
        Some(energy),
        "the rent contact is the fallback"
    );
    link_home(&mut vault, &flat, &landlord);
    assert_eq!(payee_of(&vault.doc, &flat.id), Some(landlord));
}

#[test]
fn a_bill_payment_gets_the_property_company() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    let landlord = company(&mut vault, "Landlord");
    link_home(&mut vault, &flat, &landlord);
    read(&mut vault, &flat, "100", "2026-10", Some(1));
    let paid = pay(
        &mut vault,
        &flat,
        "2026-10",
        vec![line(&flat, "250", "150", None)],
    )
    .unwrap();
    assert_eq!(paid[0].meta().contact_id, Some(landlord));
}

#[test]
fn the_month_bill_leaves_the_rent_out() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault);
    let rent = utility(&mut vault, &flat.id, "Rent", rent_kind(None));
    utility(
        &mut vault,
        &flat.id,
        "Internet",
        UtilityKind::Static {
            amount: amount("700"),
        },
    );
    let bill = utility_bill(&vault.books(), &flat.id, "2026-10", "UTC", 0).unwrap();
    assert!(bill.lines.iter().all(|line| line.item.id != rent.id));
    assert_eq!(bill.lines.len(), 2);
    assert!(bill.total < amount("18000"));
}
