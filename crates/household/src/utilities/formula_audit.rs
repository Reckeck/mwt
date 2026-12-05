//! A meter's formula against what was really paid: the months side by side and the formulas
//! that would have given the paid money (the bill-move audit, Part C). Pure, read-only.

use kopek_base::Amount;
use kopek_base::calendar::Calendar;
use kopek_base::error::{Error, Result};
use kopek_base::utilities_formula;
use kopek_model::UtilityKind;
use kopek_money::books::Books;

use super::items::utility_item;
use super::month::{metered_amount, monthly_readings, zones_of};
use super::payments::paid_by_month;
use super::rates::item_at;
use super::trend::hundred;

/// A fit «matches» when every month is within this share of what was paid, %.
const MATCH_PCT: u32 = 1;

/// One paid month: what the formula gave and what was paid.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct AuditMonth {
    pub period: String,
    pub consumption: Amount,
    pub formula_amount: Amount,
    pub paid: Amount,
    /// `paid − formula_amount`.
    pub diff: Amount,
    /// `diff` to `formula_amount`, %; zero when the formula gave nothing.
    pub diff_pct: Amount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum FitKind {
    /// `tariff * used`.
    Tariff,
    /// `tariff * used + fee`.
    TariffFee,
    /// The current formula times a factor.
    Factor,
    /// The current formula plus a fee.
    Fee,
}

/// A candidate formula fitted to the paid months.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct FormulaFit {
    pub kind: FitKind,
    /// In the formula syntax, ready to be written to the item.
    pub formula: String,
    pub tariff: Option<Amount>,
    pub fee: Option<Amount>,
    pub factor: Option<Amount>,
    /// The largest `|paid − fit|` over the months.
    pub max_miss: Amount,
    /// The largest miss to what was paid, %.
    pub max_miss_pct: Amount,
    pub matches: bool,
}

#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct FormulaAudit {
    pub months: Vec<AuditMonth>,
    /// Best first (the smallest largest miss).
    pub fits: Vec<FormulaFit>,
    /// One paid month only: the offer is a guess.
    pub note_few_months: bool,
}

/// The paid months of a meter, the formulas that would have given the paid money.
pub fn formula_audit(books: &Books<'_>, item_id: &str, zone: &str) -> Result<FormulaAudit> {
    let doc = books.doc();
    let item = utility_item(doc, item_id)?;
    let UtilityKind::Metered { formula, .. } = &item.kind else {
        return Err(Error::InvalidInput(format!(
            "utility {item_id} is not a meter"
        )));
    };
    let paid = paid_by_month(books, item, &Calendar::new(zone));
    let months: Vec<AuditMonth> = monthly_readings(doc, &item.id)
        .into_iter()
        .filter_map(|(period, readings)| {
            let consumption = readings.consumption()?;
            let formula_amount = metered_amount(&item_at(item, &period), &readings)
                .ok()
                .flatten()?;
            let paid = paid.get(&period).copied().filter(|sum| sum.is_positive())?;
            let diff = paid - formula_amount;
            Some(AuditMonth {
                period,
                consumption,
                formula_amount,
                paid,
                diff,
                diff_pct: (diff / formula_amount * hundred()).round(2),
            })
        })
        .collect();
    let current = current_text(formula.as_deref());
    let mut fits = candidates(&months, &current);
    fits.retain(|fit| utilities_formula::check(&fit.formula, &zones_of(item)).is_ok());
    fits.sort_by_key(|fit| fit.max_miss);
    Ok(FormulaAudit {
        note_few_months: months.len() < 2,
        months,
        fits,
    })
}

/// The item's own formula, else the plain tariff bill written as one.
fn current_text(formula: Option<&str>) -> String {
    formula
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map_or_else(|| "tariff * used".to_string(), str::to_string)
}

fn candidates(months: &[AuditMonth], current: &str) -> Vec<FormulaFit> {
    let sum = |value: fn(&AuditMonth) -> Amount| {
        months
            .iter()
            .fold(Amount::ZERO, |total, month| total + value(month))
    };
    let (used, paid, billed) = (
        sum(|month| month.consumption),
        sum(|month| month.paid),
        sum(|month| month.formula_amount),
    );
    let mut out = Vec::new();
    if months.is_empty() {
        return out;
    }
    if used.is_positive() {
        let tariff = (paid / used).round(4);
        out.push(score(
            FitKind::Tariff,
            format!("{} * used", number(tariff)),
            Params {
                tariff: Some(tariff),
                ..Params::default()
            },
            months,
            |month| month.consumption * tariff,
        ));
    }
    if let Some((tariff, fee)) = least_squares(months) {
        out.push(score(
            FitKind::TariffFee,
            format!("{} * used{}", number(tariff), signed(fee)),
            Params {
                tariff: Some(tariff),
                fee: Some(fee),
                ..Params::default()
            },
            months,
            |month| month.consumption * tariff + fee,
        ));
    }
    if billed.is_positive() {
        let factor = (paid / billed).round(4);
        out.push(score(
            FitKind::Factor,
            format!("({current}) * {}", number(factor)),
            Params {
                factor: Some(factor),
                ..Params::default()
            },
            months,
            |month| month.formula_amount * factor,
        ));
    }
    let fee = ((paid - billed) / Amount::from(months.len() as u32)).round(2);
    out.push(score(
        FitKind::Fee,
        format!("({current}){}", signed(fee)),
        Params {
            fee: Some(fee),
            ..Params::default()
        },
        months,
        |month| month.formula_amount + fee,
    ));
    out
}

/// `paid = tariff * used + fee` over the months; needs two different usages.
fn least_squares(months: &[AuditMonth]) -> Option<(Amount, Amount)> {
    let first = months.first()?.consumption;
    if months.iter().all(|month| month.consumption == first) {
        return None;
    }
    let count = Amount::from(months.len() as u32);
    let [used, paid, squares, products] = months.iter().fold(
        [Amount::ZERO; 4],
        |[used, paid, squares, products], month| {
            [
                used + month.consumption,
                paid + month.paid,
                squares + month.consumption * month.consumption,
                products + month.consumption * month.paid,
            ]
        },
    );
    let tariff = ((count * products - used * paid) / (count * squares - used * used)).round(4);
    let fee = ((paid - tariff * used) / count).round(2);
    Some((tariff, fee))
}

#[derive(Default)]
struct Params {
    tariff: Option<Amount>,
    fee: Option<Amount>,
    factor: Option<Amount>,
}

fn score(
    kind: FitKind,
    formula: String,
    params: Params,
    months: &[AuditMonth],
    predict: impl Fn(&AuditMonth) -> Amount,
) -> FormulaFit {
    let mut max_miss = Amount::ZERO;
    let mut max_miss_pct = Amount::ZERO;
    for month in months {
        let miss = (month.paid - predict(month).round(2)).abs();
        max_miss = max_miss.max(miss);
        max_miss_pct = max_miss_pct.max((miss / month.paid * hundred()).round(2));
    }
    FormulaFit {
        kind,
        formula,
        tariff: params.tariff,
        fee: params.fee,
        factor: params.factor,
        max_miss,
        max_miss_pct,
        matches: max_miss_pct <= Amount::from(MATCH_PCT),
    }
}

fn number(value: Amount) -> String {
    value.into_inner().normalize().to_string()
}

/// ` + 100` or ` - 20`.
fn signed(fee: Amount) -> String {
    if fee.is_negative() {
        format!(" - {}", number(fee.abs()))
    } else {
        format!(" + {}", number(fee))
    }
}
