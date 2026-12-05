//! Utilities entered for past months (Q93b, «За прошлые месяцы…»): data
//! moved from elsewhere. Each month gets its readings and one payment dated
//! in it, priced as the item was then. A month already paid is skipped, so a
//! second run writes nothing.

use std::collections::BTreeSet;

use kopek_base::Amount;
use kopek_base::calendar::{self, Calendar, clamp_day, first_of_month};
use kopek_base::error::{Error, Result};
use kopek_model::{AssetRef, KindDetails, PaymentTx, PriceStamp, Transaction, TxMeta};
use kopek_model::{MeterReading, UtilityItem, UtilityKind, VaultDoc};

use super::items::{payee_of, utility_item};
use super::month::{metered_amount, monthly_readings};
use super::pay::BillPlan;
use super::payments::{month_period, payment_month};
use super::rates::item_at;
use super::readings::{ReadingInput, ReadingNamer, plan_reading};
use super::types::ZoneReadingInput;
use crate::property_links::item_payments;

/// One past month as typed: the meter's reading (or one per zone), or the
/// amount of a fixed bill or the rent (empty = the price in force then).
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BackdateUtilityRow {
    /// `YYYY-MM`.
    pub period: String,
    #[serde(default)]
    pub reading: Option<Amount>,
    #[serde(default)]
    pub zone_readings: Vec<ZoneReadingInput>,
    #[serde(default)]
    pub amount: Option<Amount>,
}

#[derive(Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BackdateUtilityInput {
    pub item_id: String,
    pub rows: Vec<BackdateUtilityRow>,
    /// Record the readings only, book no payment.
    #[serde(default)]
    pub readings_only: bool,
    /// The wallet to pay from when the item has none of its own.
    #[serde(default)]
    pub store_id: Option<String>,
}

/// What a back-dated run wrote: the ids its undo takes back.
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BackdateUtilityResult {
    pub readings: Vec<MeterReading>,
    pub payments: Vec<Transaction>,
}

/// The rules a back-dated run needs from outside: the ledger's transaction
/// rules, the reading namer, the time zone and now.
pub struct BackdateContext<'ctx> {
    pub prepare: &'ctx dyn Fn(&mut Transaction) -> Result<()>,
    pub name: ReadingNamer<'ctx>,
    pub zone: &'ctx str,
    pub now_iso: &'ctx str,
    pub now_secs: i64,
}

fn paid_months(doc: &VaultDoc, item: &UtilityItem, cal: &Calendar) -> BTreeSet<String> {
    item_payments(doc, item)
        .map(|payment| payment_month(&payment.meta, cal))
        .collect()
}

/// The day a month's payment gets: the property's pay day, else the
/// month's last day; never after today.
fn pay_date(
    doc: &VaultDoc,
    item: &UtilityItem,
    month: chrono::NaiveDate,
    cal: &Calendar,
    now: i64,
) -> Result<i64> {
    let pay_day = doc
        .stores
        .iter()
        .find(|store| store.id == item.property_id)
        .and_then(|store| store.property.as_ref())
        .and_then(|info| info.utilities_pay_day);
    let last_day = calendar::next_month(month) - chrono::Duration::days(1);
    let wanted = pay_day.map_or(last_day, |day| clamp_day(month, day));
    let today = cal.date_of(now);
    if first_of_month(month) > today {
        return Err(Error::InvalidInput(format!(
            "{} is still ahead",
            calendar::month_key(month)
        )));
    }
    Ok(cal.at_local(wanted.min(today), 12))
}

/// The amount of a month: the typed one, else what the readings come to
/// (metered) or the price in force then (fixed, rent).
fn month_amount(
    item: &UtilityItem,
    row: &BackdateUtilityRow,
    stored: &[MeterReading],
) -> Result<Option<Amount>> {
    if let Some(amount) = row.amount {
        return Ok(Some(amount));
    }
    let priced = item_at(item, &row.period);
    match &priced.kind {
        UtilityKind::Metered { .. } => {
            let scratch = VaultDoc {
                utility_items: vec![item.clone()],
                meter_readings: stored.to_vec(),
                ..VaultDoc::default()
            };
            let Some(month) = monthly_readings(&scratch, &item.id).remove(&row.period) else {
                return Ok(None);
            };
            metered_amount(&priced, &month).map_err(|issue| {
                Error::InvalidInput(format!(
                    "{}: formula, character {}: {}",
                    item.name, issue.position, issue.text_en
                ))
            })
        }
        UtilityKind::Static { amount } | UtilityKind::Housing { amount, .. } => Ok(Some(*amount)),
    }
}

fn row_readings(row: &BackdateUtilityRow) -> Vec<(Amount, Option<&str>)> {
    if row.zone_readings.is_empty() {
        return row.reading.map(|value| (value, None)).into_iter().collect();
    }
    row.zone_readings
        .iter()
        .map(|zoned| (zoned.reading, Some(zoned.zone.as_str())))
        .collect()
}

fn payment(
    payee: Option<String>,
    item: &UtilityItem,
    store_id: &str,
    amount: Amount,
    timestamp: String,
    month: chrono::NaiveDate,
) -> Transaction {
    let code = item.currency.to_uppercase();
    let mut meta = TxMeta::new(&item.name);
    meta.categories = vec![item.category.clone()];
    meta.utility_item_id = Some(item.id.clone());
    meta.contact_id = payee;
    meta.timestamp = timestamp;
    meta.period = Some(month_period(month));
    Transaction::Payment(PaymentTx {
        meta,
        store_id: store_id.to_string(),
        asset: AssetRef::fiat(&code, &code),
        amount,
        fee: None,
        to: None,
        details: KindDetails::default(),
        price: PriceStamp::default(),
    })
}

/// The readings and payments of `input`, month by month, oldest first.
/// Writes nothing; all or nothing.
pub fn plan_backdate_utility(
    doc: &VaultDoc,
    input: &BackdateUtilityInput,
    ctx: &BackdateContext<'_>,
) -> Result<BillPlan> {
    let item = utility_item(doc, &input.item_id)?;
    let cal = Calendar::new(ctx.zone);
    let paid = paid_months(doc, item, &cal);
    let store_id = item
        .store_id
        .clone()
        .or_else(|| input.store_id.clone())
        .filter(|id| !id.trim().is_empty());
    let mut rows = input.rows.clone();
    rows.sort_by(|left, right| left.period.cmp(&right.period));
    let mut stored = doc.meter_readings.clone();
    let mut plan = BillPlan {
        readings: Vec::new(),
        payments: Vec::new(),
    };
    for row in &rows {
        let month = calendar::parse_month(&row.period).ok_or_else(|| {
            Error::InvalidInput(format!("month {}: expected YYYY-MM", row.period))
        })?;
        if paid.contains(&calendar::month_key(month)) {
            continue;
        }
        let timestamp = pay_date(doc, item, month, &cal, ctx.now_secs)?;
        for (value, zone) in row_readings(row) {
            let input = ReadingInput {
                item_id: &item.id,
                value,
                period: &row.period,
                day: None,
                zone,
                restart: false,
            };
            let reading = plan_reading(&doc.utility_items, &stored, input, ctx.name, ctx.now_iso)?;
            if stored
                .iter()
                .any(|known| known.id == reading.id && known.value == reading.value)
            {
                continue;
            }
            stored.retain(|known| known.id != reading.id);
            stored.push(reading.clone());
            plan.readings.push(reading);
        }
        if input.readings_only {
            continue;
        }
        let Some(amount) = month_amount(item, row, &stored)?.filter(Amount::is_positive) else {
            continue;
        };
        let store_id = store_id.as_deref().ok_or_else(|| {
            Error::InvalidInput(format!("{}: pick the store to pay from", item.name))
        })?;
        let mut tx = payment(
            payee_of(doc, &item.property_id),
            item,
            store_id,
            amount,
            calendar::iso(timestamp),
            month,
        );
        (ctx.prepare)(&mut tx)?;
        plan.payments.push(tx);
    }
    Ok(plan)
}
