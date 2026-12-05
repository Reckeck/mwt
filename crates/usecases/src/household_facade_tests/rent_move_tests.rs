//! Moving rent to another room of the same company: the credit for the old room's unused
//! days, the deposit change, the new room's first bill and the automation carried over.

use crate::household::utilities::*;
use crate::model::planning::{Schedule, TransactionDraft, UtilityItem, UtilityKind};
use crate::model::store::StoreKind;
use crate::model::transaction::Transaction;
use crate::service::Session;
use crate::service::test_support::*;
use crate::usecases::household::rent_move as scenario;
use crate::usecases::household::utilities;
use pretty_assertions::assert_eq;

const MOVE_DAY: &str = "2026-12-11";

fn rent_kind(amount_text: &str, deposit: Option<&str>, automation: Option<String>) -> UtilityKind {
    UtilityKind::Housing {
        amount: amount(amount_text),
        deposit: deposit.map(amount),
        due_day: 1,
        automation_id: automation,
        contract_from: Some("2026-01-01".into()),
        contract_to: None,
        remind_days: 30,
        contact_id: None,
    }
}

fn draft(flat: &str, kind: UtilityKind) -> UtilityDraft {
    UtilityDraft {
        name: "Room 1".into(),
        active: true,
        kind,
        currency: "thb".into(),
        property_id: flat.into(),
        store_id: None,
        category: "utilities".into(),
    }
}

struct Fixture {
    _dir: tempfile::TempDir,
    vault: Session,
    flat: String,
    wallet: String,
    room: UtilityItem,
}

fn fixture(deposit: Option<&str>, automation: Option<String>) -> Fixture {
    let (dir, mut vault) = setup();
    let flat = store(&mut vault, "Flat", StoreKind::Property, None);
    let wallet = store(&mut vault, "Card", StoreKind::Bank, None);
    let room = utilities::create_utility_item(
        &mut vault,
        draft(&flat, rent_kind("18000", deposit, automation)),
    )
    .unwrap();
    Fixture {
        _dir: dir,
        vault,
        flat,
        wallet,
        room,
    }
}

fn pay(fix: &mut Fixture, item: &UtilityItem, period: &str, value: &str) {
    utilities::pay_utility_bill(
        &mut fix.vault,
        PayUtilityBillInput {
            property_id: fix.flat.clone(),
            period: period.into(),
            store_id: fix.wallet.clone(),
            timestamp: Some(format!("{period}-01T12:00:00Z")),
            lines: vec![PayUtilityLine {
                item_id: item.id.clone(),
                amount: amount(value),
                reading: None,
                reading_day: None,
                zone_readings: Vec::new(),
                move_split: None,
            }],
        },
        "UTC",
    )
    .unwrap();
}

fn input(fix: &Fixture) -> RentMoveInput {
    RentMoveInput {
        item_id: fix.room.id.clone(),
        move_date: MOVE_DAY.into(),
        new_name: "Room 2".into(),
        amount: amount("25000"),
        due_day: 5,
        deposit: None,
        contract_to: None,
        credit: None,
        credit_formula: None,
    }
}

fn preview(fix: &Fixture, input: &RentMoveInput) -> RentMovePreview {
    scenario::preview_move(&fix.vault, input, "UTC").unwrap()
}

fn first_bill(fix: &Fixture, item: &UtilityItem, period: &str) -> UtilityPaymentDraft {
    utility_payment_draft(
        &fix.vault.books(),
        &item.id,
        period,
        "UTC",
        secs("2026-12-12T09:00:00Z"),
    )
    .unwrap()
}

fn draft_amount(draft: &UtilityPaymentDraft) -> kopek_base::Amount {
    match &draft.transaction {
        Transaction::Payment(payment) => payment.amount,
        other => panic!("not a payment: {other:?}"),
    }
}

#[test]
fn the_credit_is_the_unused_days_of_the_paid_month() {
    let mut fix = fixture(None, None);
    let room = fix.room.clone();
    pay(&mut fix, &room, "2026-12", "18000");
    let shown = preview(&fix, &input(&fix));
    assert_eq!((shown.days_used, shown.days_left), (10, 21));
    assert_eq!(shown.computed, amount("12193.55"));
    assert_eq!(shown.credit, amount("12193.55"));
    assert_eq!(shown.first_payment, amount("12806.45"));
}

#[test]
fn a_rate_changed_before_the_move_prices_the_credit() {
    let mut fix = fixture(None, None);
    let room = fix.room.clone();
    utilities::update_utility_item_from(
        &mut fix.vault,
        &room.id,
        draft(&fix.flat, rent_kind("20000", None, None)),
        Some("2026-12"),
    )
    .unwrap();
    pay(&mut fix, &room, "2026-12", "20000");
    assert_eq!(preview(&fix, &input(&fix)).computed, amount("13548.39"));
}

#[test]
fn a_rate_changed_after_the_move_does_not_reprice_the_credit() {
    let mut fix = fixture(None, None);
    let room = fix.room.clone();
    utilities::update_utility_item_from(
        &mut fix.vault,
        &room.id,
        draft(&fix.flat, rent_kind("20000", None, None)),
        Some("2027-01"),
    )
    .unwrap();
    pay(&mut fix, &room, "2026-12", "18000");
    assert_eq!(preview(&fix, &input(&fix)).computed, amount("12193.55"));
}

#[test]
fn a_company_formula_counts_the_days_its_own_way() {
    let mut fix = fixture(None, None);
    let room = fix.room.clone();
    pay(&mut fix, &room, "2026-12", "18000");
    let mut custom = input(&fix);
    custom.credit_formula = Some("amount / 30 * days_left".into());
    assert_eq!(preview(&fix, &custom).computed, amount("12600"));
    custom.credit_formula = Some("amount / nope".into());
    assert!(preview(&fix, &custom).issue.is_some());
    assert!(scenario::move_rent(&mut fix.vault, &custom, "UTC").is_err());
}

#[test]
fn nothing_paid_ahead_gives_no_credit() {
    let fix = fixture(None, None);
    let shown = preview(&fix, &input(&fix));
    assert_eq!(shown.computed, amount("0"));
    assert_eq!(shown.first_payment, amount("25000"));
}

#[test]
fn a_typed_credit_overrides_the_computed_one() {
    let mut fix = fixture(None, None);
    let room = fix.room.clone();
    pay(&mut fix, &room, "2026-12", "18000");
    let mut typed = input(&fix);
    typed.credit = Some(amount("5000"));
    let shown = preview(&fix, &typed);
    assert_eq!((shown.credit, shown.manual), (amount("5000"), true));
    let moved = scenario::move_rent(&mut fix.vault, &typed, "UTC").unwrap();
    let credit = moved.new.move_credit.unwrap();
    assert_eq!((credit.amount, credit.manual), (amount("5000"), true));
}

#[test]
fn a_bigger_deposit_adds_its_difference_to_the_first_bill() {
    let mut fix = fixture(Some("18000"), None);
    let room = fix.room.clone();
    pay(&mut fix, &room, "2026-12", "18000");
    let mut bigger = input(&fix);
    bigger.deposit = Some(amount("25000"));
    let moved = scenario::move_rent(&mut fix.vault, &bigger, "UTC").unwrap();
    let bill = first_bill(&fix, &moved.new, "2026-12");
    assert!(bill.includes_deposit);
    // 25000 - 12193.55 + (25000 - 18000)
    assert_eq!(draft_amount(&bill), amount("19806.45"));
    assert_eq!(bill.credit, Some(amount("12193.55")));
}

#[test]
fn a_smaller_deposit_is_part_of_the_credit() {
    let mut fix = fixture(Some("18000"), None);
    let room = fix.room.clone();
    pay(&mut fix, &room, "2026-12", "18000");
    let mut smaller = input(&fix);
    smaller.deposit = Some(amount("10000"));
    let moved = scenario::move_rent(&mut fix.vault, &smaller, "UTC").unwrap();
    let bill = first_bill(&fix, &moved.new, "2026-12");
    assert!(!bill.includes_deposit);
    assert_eq!(bill.credit, Some(amount("20193.55")));
    assert_eq!(draft_amount(&bill), amount("4806.45"));
}

#[test]
fn only_the_first_bill_of_the_new_room_carries_the_credit() {
    let mut fix = fixture(None, None);
    let room = fix.room.clone();
    pay(&mut fix, &room, "2026-12", "18000");
    let moved = {
        let request = input(&fix);
        scenario::move_rent(&mut fix.vault, &request, "UTC").unwrap()
    };
    assert_eq!(
        draft_amount(&first_bill(&fix, &moved.new, "2026-12")),
        amount("12806.45")
    );
    let new_room = moved.new.clone();
    pay(&mut fix, &new_room, "2026-12", "12806.45");
    let next = first_bill(&fix, &new_room, "2027-01");
    assert_eq!(draft_amount(&next), amount("25000"));
    assert_eq!(next.credit, None);
}

#[test]
fn the_old_room_ends_the_day_before_and_makes_no_bills_after() {
    let mut fix = fixture(None, None);
    let room = fix.room.clone();
    pay(&mut fix, &room, "2026-12", "18000");
    let moved = {
        let request = input(&fix);
        scenario::move_rent(&mut fix.vault, &request, "UTC").unwrap()
    };
    let UtilityKind::Housing {
        contract_to,
        automation_id,
        ..
    } = &moved.old.kind
    else {
        panic!("not rent")
    };
    assert_eq!(contract_to.as_deref(), Some("2026-12-10"));
    assert_eq!(*automation_id, None);
    assert!(!moved.old.active);
    // Rent is no part of the month's bill: neither room is listed.
    let bill = utility_bill(&fix.vault.books(), &fix.flat, "2027-01", "UTC", 0).unwrap();
    assert!(bill.lines.is_empty());
    let UtilityKind::Housing { contract_from, .. } = &moved.new.kind else {
        panic!("not rent")
    };
    assert_eq!(contract_from.as_deref(), Some(MOVE_DAY));
    assert_eq!(moved.new.rates[0].from, "2026-12");
    assert_eq!(moved.new.move_credit.as_ref().unwrap().from_item, room.id);
}

#[test]
fn the_automation_follows_the_new_room_without_a_copy() {
    let (_dir, mut vault) = setup();
    let flat = store(&mut vault, "Flat", StoreKind::Property, None);
    let wallet = store(&mut vault, "Card", StoreKind::Bank, None);
    let Transaction::Payment(rent) = payment(&wallet, "18000", "Room 1") else {
        unreachable!()
    };
    let automation = crate::usecases::planning::automations::create_automation(
        &mut vault,
        crate::planning::automations::AutomationDraft {
            time: None,
            asks: false,
            for_month_offset: None,
            operation_template_id: None,
            name: "Rent".into(),
            active: true,
            preset: None,
            schedule: Schedule::Monthly { day: 1 },
            starts_at: "2026-01-01T00:00:00Z".into(),
            template: TransactionDraft::Payment(rent),
            amount_mode: Default::default(),
            workday_shift: Default::default(),
            property_id: None,
        },
    )
    .unwrap();
    let room = utilities::create_utility_item(
        &mut vault,
        draft(&flat, rent_kind("18000", None, Some(automation.id.clone()))),
    )
    .unwrap();
    let before = vault.doc.workflows.len();
    let moved = scenario::move_rent(
        &mut vault,
        &RentMoveInput {
            item_id: room.id.clone(),
            move_date: MOVE_DAY.into(),
            new_name: "Room 2".into(),
            amount: amount("25000"),
            due_day: 5,
            deposit: None,
            contract_to: None,
            credit: None,
            credit_formula: None,
        },
        "UTC",
    )
    .unwrap();
    assert_eq!(vault.doc.workflows.len(), before);
    let UtilityKind::Housing { automation_id, .. } = &moved.new.kind else {
        panic!("not rent")
    };
    assert_eq!(automation_id.as_deref(), Some(automation.id.as_str()));
    let stored = vault
        .doc
        .workflows
        .iter()
        .filter(|workflow| workflow.id == automation.id)
        .find_map(|workflow| workflow.automation.as_ref())
        .unwrap();
    assert_eq!(stored.schedule, Schedule::Monthly { day: 5 });
    let TransactionDraft::Payment(template) = &stored.template else {
        panic!("not a payment")
    };
    assert_eq!(template.amount, amount("25000"));
    assert_eq!(
        template.meta.utility_item_id.as_deref(),
        Some(moved.new.id.as_str())
    );

    scenario::undo_rent_move(&mut vault, moved.previous.clone(), &moved.new.id).unwrap();
    let restored = vault
        .doc
        .utility_items
        .iter()
        .find(|item| item.id == room.id)
        .unwrap();
    assert_eq!(restored, &room);
    assert_eq!(vault.doc.utility_items.len(), 1);
    let stored = vault
        .doc
        .workflows
        .iter()
        .filter(|workflow| workflow.id == automation.id)
        .find_map(|workflow| workflow.automation.as_ref())
        .unwrap();
    assert_eq!(stored.schedule, Schedule::Monthly { day: 1 });
}

#[test]
fn undo_restores_the_old_room_and_refuses_once_the_new_one_is_paid() {
    let mut fix = fixture(None, None);
    let room = fix.room.clone();
    let moved = {
        let request = input(&fix);
        scenario::move_rent(&mut fix.vault, &request, "UTC").unwrap()
    };
    assert_eq!(fix.vault.doc.utility_items.len(), 2);
    let new_room = moved.new.clone();
    pay(&mut fix, &new_room, "2026-12", "25000");
    assert!(
        scenario::undo_rent_move(&mut fix.vault, moved.previous.clone(), &new_room.id).is_err()
    );
    let fresh = fixture(None, None);
    let mut other = fresh;
    let again = {
        let request = input(&other);
        scenario::move_rent(&mut other.vault, &request, "UTC").unwrap()
    };
    scenario::undo_rent_move(&mut other.vault, again.previous.clone(), &again.new.id).unwrap();
    assert_eq!(other.vault.doc.utility_items, vec![other.room.clone()]);
    assert_eq!(room.id, fix.room.id);
}

#[test]
fn editing_the_new_room_keeps_its_credit() {
    let mut fix = fixture(None, None);
    let moved = {
        let request = input(&fix);
        scenario::move_rent(&mut fix.vault, &request, "UTC").unwrap()
    };
    let saved = utilities::update_utility_item(
        &mut fix.vault,
        &moved.new.id,
        draft(&fix.flat, rent_kind("26000", None, None)),
    )
    .unwrap();
    assert_eq!(saved.move_credit, moved.new.move_credit);
}

#[test]
fn only_rent_moves() {
    let mut fix = fixture(None, None);
    let meter = utilities::create_utility_item(
        &mut fix.vault,
        draft(
            &fix.flat,
            UtilityKind::Static {
                amount: amount("10"),
            },
        ),
    )
    .unwrap();
    let mut wrong = input(&fix);
    wrong.item_id = meter.id;
    assert!(scenario::move_rent(&mut fix.vault, &wrong, "UTC").is_err());
}

#[test]
fn a_vault_item_stored_before_moves_still_reads() {
    let old = r#"{"id":"a","name":"R","active":true,"kind":{"static":{"amount":"1"}},"currency":"thb","store_id":null,"category":"utilities"}"#;
    let item: UtilityItem = serde_json::from_str(old).unwrap();
    assert_eq!((item.credit_formula, item.move_credit), (None, None));
}
