//! The rent contract (term, pages, end reminder) and the rent company
//! (payments booked through it, linking the past ones).

use crate::household::attachments::NewFile;
use crate::household::utilities::*;
use crate::model::contact::ContactKind;
use crate::model::entity_ref::{EntityKind, EntityRef};
use crate::model::planning::{ReminderSourceKind, UtilityItem, UtilityKind};
use crate::model::store::StoreKind;
use crate::service::Session;
use crate::service::test_support::*;
use crate::usecases::household::utilities as scenario;
use pretty_assertions::assert_eq;

fn rent_kind(contract_to: Option<&str>, contact_id: Option<String>) -> UtilityKind {
    UtilityKind::Housing {
        amount: amount("18000"),
        deposit: None,
        due_day: 17,
        automation_id: None,
        contract_from: Some("2026-09-01".into()),
        contract_to: contract_to.map(str::to_string),
        remind_days: 30,
        contact_id,
    }
}

fn rent_draft(flat: &str, kind: UtilityKind) -> UtilityDraft {
    UtilityDraft {
        name: "Rent".into(),
        active: true,
        kind,
        currency: "thb".into(),
        property_id: flat.into(),
        store_id: None,
        category: "utilities".into(),
    }
}

fn rent_item(vault: &mut Session, kind: UtilityKind) -> (String, UtilityItem) {
    let flat = store(vault, "Flat", StoreKind::Property, None);
    let item = scenario::create_utility_item(vault, rent_draft(&flat, kind)).unwrap();
    (flat, item)
}

fn company(vault: &mut Session, name: &str) -> String {
    crate::usecases::household::contacts::create_contact(
        vault,
        crate::household::contacts::ContactDraft {
            name: name.into(),
            kind: ContactKind::Company,
            ..Default::default()
        },
    )
    .unwrap()
    .id
}

fn pay_rent(vault: &mut Session, flat: &str, item: &UtilityItem, period: &str, wallet: &str) {
    scenario::pay_utility_bill(
        vault,
        PayUtilityBillInput {
            property_id: flat.into(),
            period: period.into(),
            store_id: wallet.into(),
            timestamp: Some(format!("{period}-17T12:00:00Z")),
            lines: vec![PayUtilityLine {
                item_id: item.id.clone(),
                amount: amount("18000"),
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

fn contacts_of_payments(vault: &Session) -> Vec<Option<String>> {
    vault
        .doc
        .transactions
        .iter()
        .map(|tx| tx.meta().contact_id.clone())
        .collect()
}

#[test]
fn a_rent_item_takes_the_pages_of_its_contract() {
    let (_dir, mut vault) = setup();
    let (_flat, item) = rent_item(&mut vault, rent_kind(Some("2027-08-31"), None));
    let owner = EntityRef::new(EntityKind::UtilityItem, item.id.clone());
    for page in 0..2u8 {
        crate::usecases::household::attachments::add_attachment_file(
            &mut vault,
            owner.clone(),
            NewFile {
                name: "page.png",
                mime: Some("image/png"),
                bytes: &[page; 16],
            },
        )
        .unwrap();
    }
    assert_eq!(vault.doc.attachments.len(), 2);
    let missing = EntityRef::new(EntityKind::UtilityItem, "nope");
    assert!(
        crate::usecases::household::attachments::add_attachment_file(
            &mut vault,
            missing,
            NewFile {
                name: "page.png",
                mime: Some("image/png"),
                bytes: &[1; 16],
            },
        )
        .is_err()
    );
}

#[test]
fn a_contract_that_ends_before_it_starts_is_refused() {
    let (_dir, mut vault) = empty_vault();
    let flat = store(&mut vault, "Flat", StoreKind::Property, None);
    let draft = rent_draft(&flat, rent_kind(Some("2026-08-31"), None));
    assert!(scenario::create_utility_item(&mut vault, draft).is_err());
    let unknown = rent_draft(&flat, rent_kind(None, Some("ghost".into())));
    assert!(scenario::create_utility_item(&mut vault, unknown).is_err());
}

#[test]
fn a_rent_item_stored_before_the_contract_still_reads() {
    let old = r#"{"housing":{"amount":"500","deposit":null,"due_day":5,"automation_id":null}}"#;
    let kind: UtilityKind = serde_json::from_str(old).unwrap();
    match kind {
        UtilityKind::Housing {
            contract_from,
            contract_to,
            remind_days,
            contact_id,
            ..
        } => {
            assert_eq!(contract_from, None);
            assert_eq!(contract_to, None);
            assert_eq!(remind_days, 30);
            assert_eq!(contact_id, None);
        }
        other => panic!("not rent: {other:?}"),
    }
}

#[test]
fn the_contract_end_gets_a_reminder_remind_days_before() {
    let (_dir, mut vault) = empty_vault();
    rent_item(&mut vault, rent_kind(Some("2027-08-31"), None));
    let now = secs("2026-12-05T08:00:00Z");
    assert!(
        crate::usecases::planning::auto_reminders::sync_auto_reminders(
            &mut vault, now, "UTC", true
        )
        .unwrap()
    );
    let ends: Vec<_> = vault
        .doc
        .reminders
        .iter()
        .filter(|reminder| {
            reminder.source.as_ref().map(|source| source.kind) == Some(ReminderSourceKind::RentEnd)
        })
        .collect();
    assert_eq!(ends.len(), 1);
    assert!(
        ends[0].due_at.starts_with("2027-08-01"),
        "{}",
        ends[0].due_at
    );
    assert!(ends[0].text.contains("31.08.2027"));
}

#[test]
fn an_ended_contract_makes_no_reminder() {
    let (_dir, mut vault) = empty_vault();
    rent_item(&mut vault, rent_kind(Some("2026-10-31"), None));
    let now = secs("2026-12-05T08:00:00Z");
    crate::usecases::planning::auto_reminders::sync_auto_reminders(&mut vault, now, "UTC", true)
        .unwrap();
    assert!(vault.doc.reminders.iter().all(|reminder| {
        reminder.source.as_ref().map(|source| source.kind) != Some(ReminderSourceKind::RentEnd)
    }));
}

#[test]
fn rent_paid_by_the_bill_names_the_company() {
    let (_dir, mut vault) = setup();
    let wallet = store(&mut vault, "Card", StoreKind::Bank, None);
    let payee = company(&mut vault, "Eden Park");
    let (flat, item) = rent_item(&mut vault, rent_kind(None, Some(payee.clone())));
    pay_rent(&mut vault, &flat, &item, "2026-11", &wallet);
    assert_eq!(contacts_of_payments(&vault), vec![Some(payee)]);
}

#[test]
fn the_past_payments_are_linked_once() {
    let (_dir, mut vault) = setup();
    let wallet = store(&mut vault, "Card", StoreKind::Bank, None);
    let (flat, item) = rent_item(&mut vault, rent_kind(None, None));
    pay_rent(&mut vault, &flat, &item, "2026-10", &wallet);
    pay_rent(&mut vault, &flat, &item, "2026-11", &wallet);
    assert_eq!(
        scenario::unlinked_rent_payments(&vault, &item.id).unwrap(),
        0
    );

    let payee = company(&mut vault, "Eden Park");
    scenario::update_utility_item(
        &mut vault,
        &item.id,
        rent_draft(&flat, rent_kind(None, Some(payee.clone()))),
    )
    .unwrap();
    assert_eq!(
        scenario::unlinked_rent_payments(&vault, &item.id).unwrap(),
        2
    );
    assert_eq!(
        scenario::relink_rent_payments(&mut vault, &item.id).unwrap(),
        2
    );
    assert_eq!(
        contacts_of_payments(&vault),
        vec![Some(payee.clone()), Some(payee)]
    );
    assert_eq!(
        scenario::relink_rent_payments(&mut vault, &item.id).unwrap(),
        0
    );
    assert_eq!(
        scenario::unlinked_rent_payments(&vault, &item.id).unwrap(),
        0
    );
}

#[test]
fn a_company_with_rent_cannot_be_deleted() {
    let (_dir, mut vault) = empty_vault();
    let payee = company(&mut vault, "Eden Park");
    rent_item(&mut vault, rent_kind(None, Some(payee.clone())));
    assert!(crate::usecases::household::contacts::delete_contact(&mut vault, &payee).is_err());
}

#[test]
fn only_an_image_page_goes_to_the_viewer() {
    let (_dir, mut vault) = setup();
    let (_flat, item) = rent_item(&mut vault, rent_kind(None, None));
    let owner = EntityRef::new(EntityKind::UtilityItem, item.id.clone());
    let attach = |vault: &mut Session, name: &str, mime: &str| {
        crate::usecases::household::attachments::add_attachment_file(
            vault,
            owner.clone(),
            NewFile {
                name,
                mime: Some(mime),
                bytes: name.as_bytes(),
            },
        )
        .unwrap()
    };
    let image = attach(&mut vault, "page-1.png", "image/png");
    let pdf = attach(&mut vault, "contract.pdf", "application/pdf");
    let (mime, bytes) =
        crate::usecases::household::attachments::preview_attachment(&vault, &image.id).unwrap();
    assert_eq!(mime, "image/png");
    assert_eq!(bytes, b"page-1.png");
    assert!(crate::usecases::household::attachments::preview_attachment(&vault, &pdf.id).is_err());
}

#[test]
fn the_homes_utility_payments_go_through_its_company_and_are_relinked_with_the_rent() {
    let (_dir, mut vault) = setup();
    let wallet = store(&mut vault, "Card", StoreKind::Bank, None);
    let (flat, rent) = rent_item(&mut vault, rent_kind(None, None));
    let water = scenario::create_utility_item(
        &mut vault,
        UtilityDraft {
            name: "Water".into(),
            kind: UtilityKind::Static {
                amount: amount("300"),
            },
            ..rent_draft(&flat, rent_kind(None, None))
        },
    )
    .unwrap();
    let pay = |vault: &mut Session, item: &UtilityItem, period: &str| {
        scenario::pay_utility_bill(
            vault,
            PayUtilityBillInput {
                property_id: flat.clone(),
                period: period.into(),
                store_id: wallet.clone(),
                timestamp: Some(format!("{period}-17T12:00:00Z")),
                lines: vec![PayUtilityLine {
                    item_id: item.id.clone(),
                    amount: amount("300"),
                    reading: None,
                    reading_day: None,
                    zone_readings: Vec::new(),
                    move_split: None,
                }],
            },
            "UTC",
        )
        .unwrap();
    };
    pay(&mut vault, &water, "2026-10");
    pay(&mut vault, &rent, "2026-10");
    let payee = company(&mut vault, "Eden Park");
    scenario::update_utility_item(
        &mut vault,
        &rent.id,
        rent_draft(&flat, rent_kind(None, Some(payee.clone()))),
    )
    .unwrap();
    assert_eq!(
        scenario::unlinked_rent_payments(&vault, &rent.id).unwrap(),
        2
    );
    assert_eq!(
        scenario::relink_rent_payments(&mut vault, &rent.id).unwrap(),
        2
    );
    pay(&mut vault, &water, "2026-11");
    assert_eq!(
        contacts_of_payments(&vault),
        vec![Some(payee.clone()), Some(payee.clone()), Some(payee)]
    );
    assert_eq!(
        scenario::relink_rent_payments(&mut vault, &rent.id).unwrap(),
        0
    );
}
