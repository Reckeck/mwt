//! Scenarios of the utilities area: each decides in `household::utilities`,
//! then ends in one `vault.transact`. The automations, the ledger rules and
//! the holdings are areas that have not moved yet; they are asked through the
//! vault.

use crate::error::Result;
use crate::household::utilities::{
    BackdateContext, BackdateUtilityInput, BackdateUtilityResult, BillPlan, FormulaAudit,
    PayUtilityBillInput, PropertySummary, ReadingInput, UtilityBill, UtilityDraft,
    UtilityPaymentDraft, link_payments, plan_add_reading, plan_backdate_utility,
    plan_create_utility, plan_delete_utility, plan_pay_utility_bill, plan_update_reading,
    plan_update_utility_from, require_reading, unlinked_payment_ids, utility_bill as bill_of,
    utility_payment_draft as draft_of,
};
use crate::kernel::tx::Tx;
use crate::model::VaultDoc;
use crate::model::planning::{MeterReading, UtilityItem};
use crate::model::planning::{TransactionDraft, UtilityKind};
use crate::model::transaction::Transaction;
use crate::model::vault::now_iso;
use crate::service::Session;
use crate::sync::sync_ids::reading_id;
use crate::{Amount, calendar};

/// The property summary: value, debt, equity and monthly costs.
pub fn property_summary(vault: &Session, store_id: &str, zone: &str) -> Result<PropertySummary> {
    crate::household::utilities::property_summary(
        &vault.books(),
        store_id,
        zone,
        calendar::now_secs(),
    )
}

/// The "Pay" for one month of an item, dated by today.
pub fn utility_payment_draft(
    vault: &Session,
    item_id: &str,
    period: &str,
    zone: &str,
) -> Result<UtilityPaymentDraft> {
    draft_of(&vault.books(), item_id, period, zone, calendar::now_secs())
}

/// The month's bill of a property, due today when the month is this one.
pub fn utility_bill(
    vault: &Session,
    property_id: &str,
    period: &str,
    zone: &str,
) -> Result<UtilityBill> {
    bill_of(
        &vault.books(),
        property_id,
        period,
        zone,
        calendar::now_secs(),
    )
}

/// A meter's formula against what was paid, with the formulas that would have given the paid money.
pub fn utility_formula_audit(vault: &Session, item_id: &str, zone: &str) -> Result<FormulaAudit> {
    crate::household::utilities::formula_audit(&vault.books(), item_id, zone)
}

fn automation_known(vault: &Session) -> impl Fn(&str) -> bool + '_ {
    |id| crate::usecases::planning::automations::automation(vault, id).is_ok()
}

/// The rent automation books its payments through the item's company too.
fn stamp_automation_company(doc: &mut VaultDoc, item: &UtilityItem) {
    let UtilityKind::Housing {
        automation_id: Some(automation_id),
        ..
    } = &item.kind
    else {
        return;
    };
    let contact_id = crate::household::utilities::payee_of(doc, &item.property_id);
    let template = doc
        .workflows
        .iter_mut()
        .filter(|workflow| workflow.id == *automation_id)
        .filter_map(|workflow| workflow.automation.as_mut())
        .map(|automation| &mut automation.template)
        .next();
    if let Some(TransactionDraft::Payment(payment)) = template {
        payment.meta.contact_id = contact_id;
    }
}

pub fn create_utility_item(vault: &mut Session, draft: UtilityDraft) -> Result<UtilityItem> {
    let item = plan_create_utility(&vault.doc, draft, &automation_known(vault))?;
    vault.transact(|tx| {
        tx.collection::<UtilityItem>().insert(item.clone())?;
        stamp_automation_company(tx.doc_mut(), &item);
        Ok(item)
    })
}

pub fn update_utility_item(
    vault: &mut Session,
    id: &str,
    draft: UtilityDraft,
) -> Result<UtilityItem> {
    update_utility_item_from(vault, id, draft, None)
}

/// Update an item whose new price holds from month `from` (`YYYY-MM`);
/// `None` corrects the price in force now. Booked payments stay as they are.
pub fn update_utility_item_from(
    vault: &mut Session,
    id: &str,
    draft: UtilityDraft,
    from: Option<&str>,
) -> Result<UtilityItem> {
    let item = plan_update_utility_from(&vault.doc, id, draft, &automation_known(vault), from)?;
    vault.transact(|tx| {
        let saved = tx.collection::<UtilityItem>().update(id, |stored| {
            *stored = item.clone();
            item
        })?;
        stamp_automation_company(tx.doc_mut(), &saved);
        Ok(saved)
    })
}

/// How many past payments of the rent item's home (rent and utilities) still name no company.
pub fn unlinked_rent_payments(vault: &Session, item_id: &str) -> Result<usize> {
    let item = crate::household::utilities::utility_item(&vault.doc, item_id)?;
    Ok(unlinked_payment_ids(&vault.doc, &item.property_id).len())
}

/// Point the home's past payments (rent and utilities) without a company at its company,
/// in one transaction; a second call changes nothing. Returns how many changed.
pub fn relink_rent_payments(vault: &mut Session, item_id: &str) -> Result<usize> {
    let item = crate::household::utilities::utility_item(&vault.doc, item_id)?;
    let ids = unlinked_payment_ids(&vault.doc, &item.property_id);
    let Some(contact_id) = crate::household::utilities::payee_of(&vault.doc, &item.property_id)
    else {
        return Ok(0);
    };
    if ids.is_empty() {
        return Ok(0);
    }
    vault.transact(|tx| {
        let changed = link_payments(tx.doc_mut(), &ids, &contact_id);
        tx.touch();
        Ok(changed)
    })
}

/// Remove an item with its meter readings; payments already made stay.
pub fn delete_utility_item(vault: &mut Session, id: &str) -> Result<()> {
    let readings = plan_delete_utility(&vault.doc, id)?;
    vault.transact(|tx| {
        for reading_id in &readings {
            tx.collection::<MeterReading>().remove(reading_id)?;
        }
        tx.collection::<UtilityItem>().remove(id).map(|_| ())
    })
}

/// Record a meter reading for a month (`YYYY-MM`) and, optionally, a day of
/// it; one already there for the same month and day is replaced. A month
/// may hold several readings (a move-out on the 15th). A meter only counts
/// up: a reading below an earlier one or above a later one is refused.
pub fn add_meter_reading(
    vault: &mut Session,
    item_id: &str,
    value: Amount,
    period: &str,
    day: Option<u8>,
    zone: Option<&str>,
) -> Result<MeterReading> {
    let input = ReadingInput {
        item_id,
        value,
        period,
        day,
        zone,
        restart: false,
    };
    let reading = plan_add_reading(&vault.doc, input, &reading_id, &now_iso())?;
    vault.transact(|tx| {
        store_reading(tx, reading.clone())?;
        Ok(reading)
    })
}

/// Correct a reading: its value and, if moved, its month and day. The
/// same rules as a new one apply against every other reading of the meter.
pub fn update_meter_reading(
    vault: &mut Session,
    id: &str,
    value: Amount,
    period: &str,
    day: Option<u8>,
) -> Result<MeterReading> {
    let moved = plan_update_reading(&vault.doc, id, value, period, day, &reading_id, &now_iso())?;
    vault.transact(|tx| {
        // The id follows the day: a reading moved to another day is the
        // record of that day (the old one is deleted).
        tx.collection::<MeterReading>().remove(&moved.old_id)?;
        store_reading(tx, moved.reading.clone())?;
        Ok(moved.reading)
    })
}

pub fn delete_meter_reading(vault: &mut Session, id: &str) -> Result<()> {
    require_reading(&vault.doc, id)?;
    vault.transact(|tx| tx.collection::<MeterReading>().remove(id).map(|_| ()))
}

/// Pay a month's bill in one go: record the meter readings, then one
/// payment per line, linked to its item. All or nothing — a line that
/// fails leaves the vault as it was.
pub fn pay_utility_bill(
    vault: &mut Session,
    input: PayUtilityBillInput,
    zone: &str,
) -> Result<Vec<Transaction>> {
    let bill = bill_of(
        &vault.books(),
        &input.property_id,
        &input.period,
        zone,
        calendar::now_secs(),
    )?;
    let plan = plan_pay_utility_bill(
        &vault.doc,
        &input,
        &bill,
        &|tx| crate::usecases::money::transactions::prepare_transaction(vault, tx),
        &reading_id,
        &now_iso(),
    )?;
    let saved = plan.payments.clone();
    // The holdings follow the payments and the ledger derives them from the whole
    // vault, so the plan is applied and the holdings recomputed before the one
    // commit. `write_bill` emits no events, so none is dropped by `run`.
    vault.run(|tx| write_bill(tx, plan))?;
    crate::usecases::money::portfolio::recompute_holdings(vault);
    vault.transact(|tx| {
        tx.touch();
        Ok(())
    })?;
    Ok(saved)
}

/// Enter an item's past months at once (Q93b): readings and one payment per
/// month not paid yet, dated in it. All or nothing; a second run writes nothing.
pub fn backdate_utility(
    vault: &mut Session,
    input: BackdateUtilityInput,
    zone: &str,
) -> Result<BackdateUtilityResult> {
    let now = now_iso();
    let plan = plan_backdate_utility(
        &vault.doc,
        &input,
        &BackdateContext {
            prepare: &|tx| crate::usecases::money::transactions::prepare_transaction(vault, tx),
            name: &reading_id,
            zone,
            now_iso: &now,
            now_secs: calendar::now_secs(),
        },
    )?;
    let done = BackdateUtilityResult {
        readings: plan.readings.clone(),
        payments: plan.payments.clone(),
    };
    if done.readings.is_empty() && done.payments.is_empty() {
        return Ok(done);
    }
    vault.run(|tx| write_bill(tx, plan))?;
    crate::usecases::money::portfolio::recompute_holdings(vault);
    vault.transact(|tx| {
        tx.touch();
        Ok(())
    })?;
    Ok(done)
}

/// Take back a back-dated run: exactly the operations and readings it wrote
/// (`ids` from its result); ids already gone are passed over.
pub fn undo_utility_backdate(vault: &mut Session, ids: &[String]) -> Result<()> {
    let payments: Vec<String> = vault
        .doc
        .transactions
        .iter()
        .map(|tx| tx.meta().id.clone())
        .filter(|id| ids.contains(id))
        .collect();
    if !payments.is_empty() {
        crate::usecases::money::bulk::delete_transactions(vault, &payments)?;
    }
    let readings: Vec<String> = vault
        .doc
        .meter_readings
        .iter()
        .map(|reading| reading.id.clone())
        .filter(|id| ids.contains(id))
        .collect();
    if readings.is_empty() {
        return Ok(());
    }
    vault.transact(|tx| {
        for id in &readings {
            tx.collection::<MeterReading>().remove(id)?;
        }
        Ok(())
    })
}

fn write_bill(tx: &mut Tx<'_>, plan: BillPlan) -> Result<()> {
    for reading in plan.readings {
        store_reading(tx, reading)?;
    }
    if !plan.payments.is_empty() {
        tx.doc_mut().transactions.extend(plan.payments);
    }
    Ok(())
}

/// Keep `reading`; one already stored under its id (same meter, zone and
/// day) is replaced.
fn store_reading(tx: &mut Tx<'_>, reading: MeterReading) -> Result<()> {
    let mut readings = tx.collection::<MeterReading>();
    if readings.get(&reading.id).is_some() {
        readings.remove(&reading.id)?;
    }
    readings.insert(reading)
}
