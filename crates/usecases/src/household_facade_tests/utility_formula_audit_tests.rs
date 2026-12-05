//! The formula audit: paid months against the meter's formula and the formulas that would match.

use crate::household::utilities::*;
use crate::model::planning::{UtilityItem, UtilityKind};
use crate::model::store::StoreKind;
use crate::service::Session;
use crate::service::test_support::*;
use crate::usecases::household::utilities as scenario;
use kopek_base::utilities_formula;
use pretty_assertions::assert_eq;

struct Flat {
    id: String,
    card: String,
    meter: UtilityItem,
}

fn flat(vault: &mut Session, formula: Option<&str>) -> Flat {
    let id = store(vault, "Flat", StoreKind::Property, None);
    let card = store(vault, "Card", StoreKind::Bank, None);
    let meter = scenario::create_utility_item(
        vault,
        UtilityDraft {
            name: "Electricity".into(),
            active: true,
            kind: UtilityKind::Metered {
                unit: "kWh".into(),
                tariff: amount("5"),
                formula: formula.map(str::to_string),
                zones: Vec::new(),
            },
            currency: "rub".into(),
            property_id: id.clone(),
            store_id: None,
            category: "utilities".into(),
        },
    )
    .unwrap();
    Flat { id, card, meter }
}

fn read(vault: &mut Session, flat: &Flat, value: &str, period: &str, day: Option<u8>) {
    scenario::add_meter_reading(vault, &flat.meter.id, amount(value), period, day, None).unwrap();
}

fn pay(
    vault: &mut Session,
    flat: &Flat,
    period: &str,
    paid: &str,
    reading: &str,
    split: Option<MoveSplitInput>,
) {
    scenario::pay_utility_bill(
        vault,
        PayUtilityBillInput {
            property_id: flat.id.clone(),
            period: period.into(),
            store_id: flat.card.clone(),
            timestamp: Some(format!("{period}-28T12:00:00Z")),
            lines: vec![PayUtilityLine {
                item_id: flat.meter.id.clone(),
                amount: amount(paid),
                reading: Some(amount(reading)),
                reading_day: None,
                zone_readings: Vec::new(),
                move_split: split,
            }],
        },
        "UTC",
    )
    .unwrap();
}

fn audit(vault: &Session, flat: &Flat) -> FormulaAudit {
    scenario::utility_formula_audit(vault, &flat.meter.id, "UTC").unwrap()
}

fn fit(audit: &FormulaAudit, kind: FitKind) -> Option<&FormulaFit> {
    audit.fits.iter().find(|fit| fit.kind == kind)
}

#[test]
fn months_paid_seven_percent_above_the_formula_fit_a_factor() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault, None);
    read(&mut vault, &flat, "0", "2026-08", Some(1));
    pay(&mut vault, &flat, "2026-09", "107", "20", None);
    pay(&mut vault, &flat, "2026-10", "160.5", "50", None);
    pay(&mut vault, &flat, "2026-11", "267.5", "100", None);
    let audit = audit(&vault, &flat);
    let november = audit.months.last().unwrap();
    assert_eq!(november.formula_amount, amount("250"));
    assert_eq!(november.diff, amount("17.5"));
    assert_eq!(november.diff_pct, amount("7"));
    let factor = fit(&audit, FitKind::Factor).unwrap();
    assert_eq!(factor.factor, Some(amount("1.07")));
    assert_eq!(factor.formula, "(tariff * used) * 1.07");
    assert!(factor.matches);
    assert!(
        audit
            .fits
            .iter()
            .all(|fit| { utilities_formula::check(&fit.formula, &[]).is_ok() })
    );
}

#[test]
fn paid_by_five_per_unit_plus_a_hundred_fits_the_tariff_and_the_fee() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault, Some("4 * used"));
    read(&mut vault, &flat, "0", "2026-08", Some(1));
    pay(&mut vault, &flat, "2026-09", "200", "20", None);
    pay(&mut vault, &flat, "2026-10", "250", "50", None);
    pay(&mut vault, &flat, "2026-11", "500", "130", None);
    let audit = audit(&vault, &flat);
    assert!(!audit.note_few_months);
    let fit = fit(&audit, FitKind::TariffFee).unwrap();
    assert_eq!(fit.tariff, Some(amount("5")));
    assert_eq!(fit.fee, Some(amount("100")));
    assert_eq!(fit.formula, "5 * used + 100");
    assert!(fit.matches);
    assert_eq!(audit.fits[0].max_miss, amount("0"));
}

#[test]
fn one_paid_month_offers_no_two_parameter_fit_and_says_so() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault, None);
    read(&mut vault, &flat, "0", "2026-10", Some(1));
    pay(&mut vault, &flat, "2026-10", "107", "20", None);
    let audit = audit(&vault, &flat);
    assert!(audit.note_few_months);
    assert_eq!(audit.months.len(), 1);
    assert!(fit(&audit, FitKind::TariffFee).is_none());
    assert!(fit(&audit, FitKind::Tariff).is_some());
}

#[test]
fn a_month_with_a_move_counts_the_summed_consumption() {
    let (_dir, mut vault) = empty_vault();
    let flat = flat(&mut vault, None);
    read(&mut vault, &flat, "100", "2026-10", Some(1));
    pay(
        &mut vault,
        &flat,
        "2026-10",
        "450",
        "40",
        Some(MoveSplitInput {
            day: 15,
            out_reading: amount("150"),
            in_reading: amount("0"),
        }),
    );
    let audit = audit(&vault, &flat);
    assert_eq!(audit.months[0].consumption, amount("90"));
    assert_eq!(audit.months[0].formula_amount, amount("450"));
}
