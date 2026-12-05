//! Paying a month's bill in one go: the meter readings of the lines, then one
//! payment per line, linked to its item. The plan is all or nothing: a line
//! that fails leaves the document as it was, because nothing is written yet.

use chrono::NaiveDate;
use kopek_base::Amount;
use kopek_base::calendar;
use kopek_base::error::{Error, Result};
use kopek_model::AssetRef;
use kopek_model::MeterReading;
use kopek_model::VaultDoc;
use kopek_model::{KindDetails, PaymentTx, PriceStamp, Transaction, TxMeta};

use super::items::{payee_of, utility_item};
use super::payments::month_period;
use super::readings::{ReadingInput, ReadingNamer, plan_reading};
use super::types::{MoveSplitInput, PayUtilityBillInput, PayUtilityLine, UtilityBill};

/// What paying a bill writes: the readings, then the payments.
#[derive(Debug, Clone, PartialEq)]
pub struct BillPlan {
    pub readings: Vec<MeterReading>,
    pub payments: Vec<Transaction>,
}

/// A reading to write: the value, its zone, its day and whether it restarts the meter.
type PlannedReading<'zone> = (Amount, Option<&'zone str>, Option<u8>, bool);

/// The three readings of a move inside the month: the old meter's last one
/// the day before, the new meter's first one on the move day (a restart), and
/// the end of the period.
fn split_readings<'zone>(
    line: &PayUtilityLine,
    split: &MoveSplitInput,
    month: NaiveDate,
) -> Result<Vec<PlannedReading<'zone>>> {
    let last_day = u8::try_from(calendar::days_in_month(month)).unwrap_or(31);
    if !line.zone_readings.is_empty() {
        return Err(Error::InvalidInput(
            "a move is not split across tariff zones".into(),
        ));
    }
    let end = line
        .reading
        .ok_or_else(|| Error::InvalidInput("a move needs the reading at the month's end".into()))?;
    let end_day = line.reading_day.unwrap_or(last_day);
    if split.day < 2 || split.day > last_day || end_day <= split.day {
        return Err(Error::InvalidInput(format!(
            "the move day {} must be from the 2nd to before the last reading's day",
            split.day
        )));
    }
    Ok(vec![
        (split.out_reading, None, Some(split.day - 1), false),
        (split.in_reading, None, Some(split.day), true),
        (end, None, Some(end_day), false),
    ])
}

/// The readings and payments of `input` against the `bill` of its month.
/// `prepare` is the transaction rules of the ledger (categories, prices,
/// validation), run on each payment in turn.
pub fn plan_pay_utility_bill(
    doc: &VaultDoc,
    input: &PayUtilityBillInput,
    bill: &UtilityBill,
    prepare: &dyn Fn(&mut Transaction) -> Result<()>,
    name: ReadingNamer<'_>,
    now: &str,
) -> Result<BillPlan> {
    let timestamp = input
        .timestamp
        .clone()
        .filter(|raw| !raw.trim().is_empty())
        .unwrap_or_else(|| bill.due_at.clone());
    let month = calendar::parse_month(&bill.period)
        .ok_or_else(|| Error::InvalidInput(format!("month {}: expected YYYY-MM", bill.period)))?;
    // Readings of this bill count against each other, as if already stored.
    let mut stored = doc.meter_readings.clone();
    let mut plan = BillPlan {
        readings: Vec::new(),
        payments: Vec::new(),
    };
    for line in &input.lines {
        if !line.amount.is_positive() {
            continue;
        }
        let item = utility_item(doc, &line.item_id)?;
        if item.property_id != input.property_id {
            return Err(Error::InvalidInput(format!(
                "{} belongs to another property",
                item.name
            )));
        }
        let mut readings = Vec::new();
        if let Some(split) = &line.move_split {
            readings.extend(split_readings(line, split, month)?);
        } else if let Some(reading) = line.reading
            && line.zone_readings.is_empty()
        {
            readings.push((reading, None, line.reading_day, false));
        }
        readings.extend(line.zone_readings.iter().map(|zoned| {
            (
                zoned.reading,
                Some(zoned.zone.as_str()),
                line.reading_day,
                false,
            )
        }));
        for (value, zone, day, restart) in readings {
            let reading = plan_reading(
                &doc.utility_items,
                &stored,
                ReadingInput {
                    item_id: &item.id,
                    value,
                    period: &bill.period,
                    day,
                    zone,
                    restart,
                },
                name,
                now,
            )?;
            stored.retain(|known| known.id != reading.id);
            stored.push(reading.clone());
            plan.readings.push(reading);
        }
        let store_id = item
            .store_id
            .clone()
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| input.store_id.clone());
        if store_id.trim().is_empty() {
            return Err(Error::InvalidInput(format!(
                "{}: pick the store to pay from",
                item.name
            )));
        }
        let code = item.currency.to_uppercase();
        let mut meta = TxMeta::new(&item.name);
        meta.categories = vec![item.category.clone()];
        meta.utility_item_id = Some(item.id.clone());
        meta.contact_id = payee_of(doc, &item.property_id);
        meta.timestamp = timestamp.clone();
        meta.period = Some(month_period(month));
        let mut tx = Transaction::Payment(PaymentTx {
            meta,
            store_id,
            asset: AssetRef::fiat(&code, &code),
            amount: line.amount,
            fee: None,
            to: None,
            details: KindDetails::default(),
            price: PriceStamp::default(),
        });
        prepare(&mut tx)?;
        plan.payments.push(tx);
    }
    Ok(plan)
}
