//! Planning data: automations, budgets, goals, reminders, alerts, rules and
//! utilities. Defined now so the vault schema breaks once (plan D11); the
//! features that use most of it arrive in later phases.

use serde::{Deserialize, Serialize};

use crate::store::{AssetRef, StoreScope};
use crate::transaction::{
    ConvertTx, PaymentTx, PriceStamp, TopupTx, Transaction, TransferTx, TxOrigin,
};
use chrono::Timelike;
use kopek_base::Amount;
use kopek_base::calendar::Calendar;

pub use kopek_base::calendar::workdays::WorkdayShift;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Schedule {
    /// Day of the month; a shorter month uses its last day.
    Monthly {
        day: u8,
    },
    /// 0 = Monday … 6 = Sunday.
    Weekly {
        weekday: u8,
    },
    EveryNDays {
        days: u16,
    },
    /// Once a quarter (a bonus): `day` of the quarter's `month` — 1 for
    /// January, April, July and October, 2 and 3 for the months after them.
    Quarterly {
        day: u8,
        month: u8,
    },
}

/// The transaction an automation creates. `meta.id`, `meta.timestamp`,
/// `meta.origin` and the price stamps are ignored and filled in when it runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum TransactionDraft {
    Topup(TopupTx),
    Payment(PaymentTx),
    Transfer(TransferTx),
    Convert(ConvertTx),
}

/// A ready-made automation a wallet offers: it decides the operation kind and
/// the category, the user fills in only the amount and the date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum AutomationPreset {
    /// A regular spending (rent of a parking spot, a subscription).
    Expense,
    /// Topping the wallet up from another one of yours.
    TopUp,
    Salary,
    CardPayment,
    ToSavings,
    DepositInterest,
    /// Dollar-cost averaging: buy the same amount on a schedule.
    DcaBuy,
    StakingReward,
    /// Moving money between exchange accounts (spot ↔ futures).
    MarketTransfer,
    RentIncome,
    PropertyTax,
    Insurance,
    Utilities,
    LoanPayment,
    /// A car's regular service.
    VehicleService,
    Fuel,
}

impl AutomationPreset {
    pub fn tx_kind(self) -> crate::transaction::TxKind {
        use crate::transaction::TxKind;
        match self {
            Self::Salary | Self::DepositInterest | Self::StakingReward | Self::RentIncome => {
                TxKind::Topup
            }
            Self::TopUp | Self::ToSavings | Self::MarketTransfer | Self::LoanPayment => {
                TxKind::Transfer
            }
            Self::DcaBuy => TxKind::Convert,
            Self::Expense
            | Self::CardPayment
            | Self::PropertyTax
            | Self::Insurance
            | Self::Utilities
            | Self::VehicleService
            | Self::Fuel => TxKind::Payment,
        }
    }

    /// Category key the operation gets, from the default set.
    pub fn category(self) -> Option<&'static str> {
        match self {
            Self::Salary => Some("salary"),
            Self::DepositInterest => Some("deposit_interest"),
            Self::StakingReward => Some("staking"),
            Self::RentIncome => Some("rent_income"),
            Self::ToSavings => Some("savings"),
            Self::DcaBuy => Some("trading"),
            Self::MarketTransfer | Self::TopUp => Some("transfer"),
            Self::LoanPayment => Some("loan_payment"),
            Self::PropertyTax => Some("taxes"),
            Self::Insurance => Some("insurance"),
            Self::Utilities => Some("utilities"),
            Self::VehicleService => Some("repair"),
            Self::Fuel => Some("fuel"),
            Self::Expense | Self::CardPayment => None,
        }
    }
}

/// Whether an automation books the same amount each time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum AmountMode {
    /// The template's amount, every time.
    #[default]
    Fixed,
    /// Differs every time (a salary): booked at the average of the latest
    /// corrected amounts, marked approximate until the user puts in the real one.
    Varies,
}

/// What the user set in the automation form. Stored on the workflow the
/// automation runs as (`Workflow::automation`); the graph is built from it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AutomationSpec {
    /// The ready-made kind it was created from, for the wallet's list.
    #[serde(default)]
    pub preset: Option<AutomationPreset>,
    pub schedule: Schedule,
    /// First planned date, RFC3339.
    pub starts_at: String,
    pub template: TransactionDraft,
    #[serde(default)]
    pub amount_mode: AmountMode,
    /// Where a planned date on a weekend or a holiday goes.
    #[serde(default)]
    pub workday_shift: WorkdayShift,
    /// The property its operations belong to (plan G4).
    #[serde(default)]
    pub property_id: Option<String>,
    /// The local time it fires, «HH:MM»; `None` — 09:00, as before.
    #[serde(default)]
    pub time: Option<String>,
    /// It asks "yes" before it books the operation.
    #[serde(default)]
    pub asks: bool,
    /// An income only: the month it is for, in months from the one it is
    /// planned in (-1 — the previous, 0 — this one); `None` — not set.
    #[serde(default)]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub for_month_offset: Option<i8>,
    /// The operation template whose period and distribution rules a run
    /// uses; `None` — the old behaviour (spec T5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub operation_template_id: Option<String>,
}

/// An automation as the app shows it: a workflow built from an
/// [`AutomationSpec`]. Not stored as such (the vault keeps the workflow).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Automation {
    /// The workflow's id.
    pub id: String,
    pub name: String,
    pub active: bool,
    /// The ready-made kind it was created from, for the wallet's list.
    #[serde(default)]
    pub preset: Option<AutomationPreset>,
    pub schedule: Schedule,
    /// First planned date, RFC3339.
    pub starts_at: String,
    pub template: TransactionDraft,
    /// Last planned moment already processed (created, rejected or skipped).
    pub last_planned_at: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub amount_mode: AmountMode,
    #[serde(default)]
    pub workday_shift: WorkdayShift,
    /// With [`AmountMode::Varies`]: the amount the next run books (the
    /// average of the latest corrected ones); `None` — the template's.
    #[serde(default)]
    pub estimate: Option<Amount>,
    /// The property its operations belong to (plan G4).
    #[serde(default)]
    pub property_id: Option<String>,
    /// The local time it fires, «HH:MM»; `None` — 09:00, as before.
    #[serde(default)]
    pub time: Option<String>,
    /// It asks "yes" before it books the operation.
    #[serde(default)]
    pub asks: bool,
    /// An income only: the month it is for, in months from the one it is
    /// planned in (-1 — the previous, 0 — this one); `None` — not set.
    #[serde(default)]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub for_month_offset: Option<i8>,
    /// The operation template whose period and distribution rules a run
    /// uses; `None` — the old behaviour (spec T5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub operation_template_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RejectReason {
    InsufficientFunds {
        store_id: String,
        asset: AssetRef,
        required: Amount,
        available: Amount,
    },
    CreditLimitExceeded {
        store_id: String,
        limit: Amount,
        required: Amount,
    },
    /// The draft failed validation (an archived store and the like).
    Invalid { message: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum AutomationOutcome {
    Created {
        tx_id: String,
    },
    Rejected {
        reason: RejectReason,
    },
    /// The user dismissed a rejected run.
    Skipped,
}

/// One processed planned date of an automation. Never retried automatically;
/// doubles as the automation's history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AutomationRun {
    /// The workflow run's id.
    pub id: String,
    pub automation_id: String,
    pub planned_at: String,
    pub processed_at: String,
    pub outcome: AutomationOutcome,
    /// The operation was booked with an approximate amount not corrected yet.
    #[serde(default)]
    pub estimated: bool,
    /// What the operation it made moves, and in which asset.
    #[serde(default)]
    pub amount: Option<Amount>,
    #[serde(default)]
    pub symbol: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum BudgetTarget {
    Total,
    Category(String),
    Store(StoreScope),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum BudgetPeriod {
    Day,
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Budget {
    pub id: String,
    pub active: bool,
    pub target: BudgetTarget,
    pub period: BudgetPeriod,
    pub limit: Amount,
    pub currency: String,
    /// Notify when the period's spending nears the limit.
    pub warn: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Goal {
    pub id: String,
    pub name: String,
    pub active: bool,
    pub target_amount: Amount,
    pub currency: String,
    pub starts_at: String,
    pub deadline: Option<String>,
    /// Importance, 1–5.
    pub priority: u8,
    /// What the user is ready to put aside per month.
    pub monthly_commitment: Option<Amount>,
    pub scope: StoreScope,
    pub created_at: String,
    /// The calculator scenario the goal follows: "Planned by today".
    #[serde(default)]
    pub scenario_id: Option<String>,
    /// What the savings are expected to earn, percent a year, compounded
    /// monthly: the monthly need and the forecast count on it (plan B).
    #[serde(default)]
    pub expected_return: Option<Amount>,
}

/// Where a calculator scenario takes its numbers from (plan A, "From your data").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ScenarioSource {
    /// The wallets whose value is the start amount and whose deposit terms
    /// give the rate.
    pub scope: StoreScope,
    /// Finished months the average income is taken over: 3, 6 or 12.
    pub income_months: u8,
    /// Share of that income contributed each month, percent.
    pub income_pct: Amount,
}

/// A saved investment calculation, comparable with others and followed by
/// goals made from it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CalcScenario {
    pub id: String,
    pub name: String,
    pub input: kopek_base::calc::invest::InvestInput,
    #[serde(default)]
    pub source: Option<ScenarioSource>,
    /// RFC3339 of the last "Refresh from data": the numbers are a snapshot.
    #[serde(default)]
    pub prefilled_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// The capital checkup's light (plan C4), worst first in `Ord` terms last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum HealthColor {
    /// Too little history to judge: no finished month and no hand-entered month.
    NoData,
    Green,
    Yellow,
    Red,
}

/// Why the checkup shows its colour; each comes with a first step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum HealthReasonCode {
    /// No finished month of history and no hand-entered month.
    NoHistory,
    /// A loan above the key rate, or a credit card with a debt.
    CostlyLoan,
    /// A loan with no rate: it cannot be classed.
    LoanWithoutRate,
    /// Payments take more than half of income.
    DtiHigh,
    /// Payments take 30–50 % of income.
    DtiElevated,
    /// No emergency fund chosen yet.
    FundNotSet,
    /// The fund covers less than a month.
    FundBelowOne,
    /// The fund covers less than three months.
    FundBelowThree,
    /// The last three months kept less than the savings plan.
    SavingsBelowPlan,
    /// Spending grew as fast as income or faster.
    LifestyleCreep,
}

/// What the last monthly checkup notice said (plan C4, decision 28).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct HealthSnapshot {
    /// `YYYY-MM` of the check.
    pub month: String,
    pub color: HealthColor,
    pub reasons: Vec<HealthReasonCode>,
}

/// The emergency fund (plan C1): savings accounts set aside for bad times,
/// measured in months of mandatory spending. No stores = no fund.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(default)]
pub struct EmergencyFund {
    /// An explicit list of `Purpose::Savings` stores, `include_children`
    /// off: an empty `StoreScope` would mean every store.
    pub scope: StoreScope,
    /// How many months of mandatory spending the fund should cover.
    pub target_months: u8,
    /// Finished months mandatory spending is averaged over.
    pub avg_months: u8,
}

impl Default for EmergencyFund {
    fn default() -> Self {
        Self {
            scope: StoreScope {
                store_ids: Vec::new(),
                include_children: false,
            },
            target_months: 6,
            avg_months: 6,
        }
    }
}

impl EmergencyFund {
    pub fn is_set(&self) -> bool {
        !self.scope.store_ids.is_empty()
    }
}

/// A basket of the portfolio with its target share (plan F). The shares of
/// all baskets sum to 100.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AssetClass {
    pub id: String,
    /// Empty on a preset basket nobody renamed yet: the UI shows its own name.
    pub name: String,
    /// Target share, percent.
    pub target_pct: Amount,
    /// Above its target the basket gets no top-ups (the risky part).
    pub cap: bool,
}

/// An asset placed in a basket by hand; beats the store's basket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AssetClassLink {
    /// `AssetRef::key()`.
    pub asset_key: String,
    pub class_id: String,
}

/// Unit of a reminder's repeat interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RepeatUnit {
    Day,
    Week,
    Month,
    Year,
}

/// «Every `every` `unit`s»: a monthly bill is `{ every: 1, unit: month }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ReminderRepeat {
    pub every: u16,
    pub unit: RepeatUnit,
}

impl ReminderRepeat {
    /// The `count`-th occurrence after the moment `anchor`, counted from the
    /// anchor itself so the 31st stays the 31st after a short month. The step
    /// is made on the local calendar: the wall-clock time stays (09:00 stays
    /// 09:00 across a DST change) and a month too short for the day keeps its
    /// last day, the way a bank moves a payment date.
    pub fn nth(self, cal: &Calendar, anchor: i64, count: u32) -> Option<i64> {
        let steps = u32::from(self.every.max(1)).checked_mul(count)?;
        let local = cal.local(anchor);
        let date = match self.unit {
            RepeatUnit::Day => local
                .date()
                .checked_add_days(chrono::Days::new(u64::from(steps)))?,
            RepeatUnit::Week => local
                .date()
                .checked_add_days(chrono::Days::new(u64::from(steps) * 7))?,
            RepeatUnit::Month => local
                .date()
                .checked_add_months(chrono::Months::new(steps))?,
            RepeatUnit::Year => local
                .date()
                .checked_add_months(chrono::Months::new(steps.checked_mul(12)?))?,
        };
        let time = local.time();
        Some(cal.at_local_hm(date, time.hour(), time.minute()) + i64::from(time.second()))
    }
}

/// What an automatic reminder is made from (plan §15). Its `id` is the id of
/// the store, utility item, contact debt or goal it follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum ReminderSourceKind {
    LoanPayment,
    CreditCardPayment,
    Rent,
    Utilities,
    MeterReadings,
    DepositEnd,
    PdsContribution,
    LoyaltyExpiry,
    Debt,
    GoalSaving,
    GoalDeadline,
    PropertyTax,
    InterestTax,
    /// A car's insurance (ОСАГО or КАСКО) ends.
    VehicleInsurance,
    /// A car's service is due by date or by mileage.
    VehicleService,
    /// A rent contract ends.
    RentEnd,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ReminderSource {
    pub kind: ReminderSourceKind,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Reminder {
    pub id: String,
    pub text: String,
    /// RFC3339: the date and the time it is due.
    pub due_at: String,
    pub done: bool,
    /// A repeating reminder moves to its next date when done instead of
    /// staying done.
    #[serde(default)]
    pub repeat: Option<ReminderRepeat>,
    /// Set on a reminder the app keeps in step with its source.
    #[serde(default)]
    pub source: Option<ReminderSource>,
    /// An automatic reminder the user turned off; it is kept so it is not
    /// created again.
    #[serde(default)]
    pub muted: bool,
    /// The user changed the time of an automatic reminder: the sync keeps it.
    #[serde(default)]
    pub user_edited: bool,
    /// Put off until this moment (RFC3339); it is not due before.
    #[serde(default)]
    pub snoozed_until: Option<String>,
    /// An automatic reminder: the schedule it was last placed by (the day,
    /// how far ahead, the time). Only a changed schedule moves it again, so a
    /// sync never undoes «done».
    #[serde(default)]
    pub source_key: String,
    /// "Button in the reminder" (Auto-2 · 10): "Pay" opens the payment
    /// form filled with this wallet and category.
    #[serde(default)]
    pub pay: Option<ReminderPay>,
    /// Kept by hand: see `TxMeta::keep`.
    #[serde(default)]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub keep: bool,
}

/// What "Pay" in a reminder fills the payment form with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ReminderPay {
    #[serde(default)]
    pub store_id: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
}

impl Reminder {
    pub fn new(text: &str, due_at: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            text: text.trim().to_string(),
            due_at: due_at.to_string(),
            done: false,
            repeat: None,
            source: None,
            muted: false,
            user_edited: false,
            snoozed_until: None,
            source_key: String::new(),
            pay: None,
            keep: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum AlertCondition {
    Above,
    Below,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PriceAlert {
    pub id: String,
    pub asset: AssetRef,
    pub condition: AlertCondition,
    pub price: Amount,
    pub currency: String,
    pub active: bool,
    pub triggered_at: Option<String>,
    /// The threshold `triggered_at` belongs to ([`PriceAlert::fingerprint`] when it
    /// fired). `None` counts as fired.
    #[cfg_attr(feature = "ts", ts(optional))]
    pub triggered_for: Option<String>,
    /// The exchange whose terminal set the alert; `None` for a vault-wide one.
    #[serde(default)]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub store_id: Option<String>,
    /// Fires again each time the price crosses back: re-armed once the
    /// condition stops holding. Off — fires once and stays triggered.
    #[serde(default)]
    pub repeats: bool,
}

impl PriceAlert {
    /// What the alert watches for: asset, condition, price and currency. The
    /// price is normalized, so 100 and 100.0 are the same threshold.
    pub fn fingerprint(&self) -> String {
        let condition = match self.condition {
            AlertCondition::Above => "above",
            AlertCondition::Below => "below",
        };
        format!(
            "{}|{condition}|{}|{}",
            self.asset.key(),
            self.price.0.normalize(),
            self.currency.to_lowercase()
        )
    }

    /// Fired on the threshold it has now. A firing recorded for another
    /// threshold (an edit and a firing met on two devices) no longer counts.
    pub fn is_triggered(&self) -> bool {
        self.triggered_at.is_some()
            && self
                .triggered_for
                .as_deref()
                .is_none_or(|stamped| stamped == self.fingerprint())
    }
}

/// «If the comment or the contact name contains `pattern`, use `category`.»
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CategorizationRule {
    pub id: String,
    /// Case-insensitive substring.
    pub pattern: String,
    /// Category key.
    pub category: String,
    pub active: bool,
    /// Lower runs first.
    pub order: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum UtilityKind {
    /// Billed by meter: consumption × tariff, or the user's own formula.
    Metered {
        unit: String,
        tariff: Amount,
        /// The bill by a formula (`utilities_formula`); `None` = consumption × tariff.
        #[serde(default)]
        formula: Option<String>,
        /// Tariff zones of a multi-rate meter ("day", "night"): a reading per
        /// zone; empty = one reading.
        #[serde(default)]
        zones: Vec<String>,
    },
    /// A fixed amount, re-used from last time.
    Static { amount: Amount },
    /// Rent: a monthly amount, a deposit with the first payment, a due day.
    Housing {
        amount: Amount,
        deposit: Option<Amount>,
        due_day: u8,
        automation_id: Option<String>,
        /// The contract term, `YYYY-MM-DD`; its pages are attachments of the item.
        #[serde(default)]
        contract_from: Option<String>,
        #[serde(default)]
        contract_to: Option<String>,
        /// Days before `contract_to` the end reminder fires.
        #[serde(default = "default_remind_days")]
        remind_days: u16,
        /// The company (contact) the rent is paid to.
        #[serde(default)]
        contact_id: Option<String>,
    },
}

/// Days before a contract ends that its reminder fires, when none is stored.
const DEFAULT_REMIND_DAYS: u16 = 30;

fn default_remind_days() -> u16 {
    DEFAULT_REMIND_DAYS
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct UtilityItem {
    pub id: String,
    pub name: String,
    pub active: bool,
    pub kind: UtilityKind,
    pub currency: String,
    /// The property (a top-level `property` wallet) the bill belongs to.
    #[serde(default)]
    pub property_id: String,
    /// The wallet the bill is paid from.
    pub store_id: Option<String>,
    /// Category key.
    pub category: String,
    /// The price history, oldest first: each entry holds from its month on.
    /// Empty = the values in `kind` hold for every month (an older vault).
    /// When not empty, `kind` carries the last entry's values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<UtilityRate>>", optional))]
    pub rates: Vec<UtilityRate>,
    /// Rent: how the unused days of this room are credited when moving to another room of
    /// the company (`amount`, `days_in_month`, `days_used`, `days_left`); `None` = the default
    /// `amount / days_in_month * days_left`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub credit_formula: Option<String>,
    /// Rent: this room replaced another one of the company; set on the new room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub move_credit: Option<MoveCredit>,
}

/// What the new room's first payment is reduced by after a move: the unused part of the
/// previous room's paid period and the change of the deposit. Never a transaction itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct MoveCredit {
    /// The room moved from.
    pub from_item: String,
    /// The month of the move, `YYYY-MM`.
    pub month: String,
    /// The credit for the previous room's unused days.
    pub amount: Amount,
    /// The amount was typed, not computed.
    #[serde(default)]
    pub manual: bool,
    /// New deposit minus the old one: added to the first payment when positive, a credit
    /// when negative.
    #[serde(default)]
    pub deposit_delta: Amount,
}

impl MoveCredit {
    /// The total taken off the first payment: the days' credit plus a smaller deposit's drop
    /// (a bigger deposit is added to the payment instead).
    pub fn total_credit(&self) -> Amount {
        self.amount + (Amount::ZERO - self.deposit_delta).max(Amount::ZERO)
    }
}

/// The price of a utility from a month on: a meter's tariff and formula, a
/// fixed amount or the rent. A bill for a month uses the entry in force then.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct UtilityRate {
    /// `YYYY-MM`; empty = from the very beginning.
    pub from: String,
    #[serde(default)]
    pub tariff: Option<Amount>,
    #[serde(default)]
    pub formula: Option<String>,
    /// A fixed bill's amount or the rent.
    #[serde(default)]
    pub amount: Option<Amount>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct MeterReading {
    pub id: String,
    pub item_id: String,
    pub value: Amount,
    /// YYYY-MM.
    pub period: String,
    pub recorded_at: String,
    /// Day of the month the meter was read (1–31); `None` = the month's end.
    /// A month may hold several readings: moving out on the 15th and the
    /// next flat's first reading the same day.
    pub day: Option<u8>,
    /// The tariff zone of a multi-rate meter; `None` for a one-rate one.
    #[serde(default)]
    pub zone: Option<String>,
    /// A new meter starts here (a move): the readings before it are not its
    /// base, and it may be below them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restart: bool,
}

impl MeterReading {
    /// Order in time: by month, then by day. A reading without a day (an
    /// older vault, or a bill paid without one) stands on the day it was
    /// entered when that falls in its month, else at the month's end — so a
    /// reading taken later in the same month is not mistaken for an earlier one.
    pub fn sort_key(&self) -> (String, u8) {
        (self.period.clone(), self.effective_day())
    }

    fn effective_day(&self) -> u8 {
        if let Some(day) = self.day {
            return day;
        }
        self.recorded_at
            .strip_prefix(self.period.as_str())
            .and_then(|rest| rest.strip_prefix('-'))
            .and_then(|rest| rest.get(..2))
            .and_then(|day| day.parse().ok())
            .unwrap_or(u8::MAX)
    }
}

/// One entry of an envelope's journal: how much was put in (positive) or
/// taken out (negative).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct EnvelopeMove {
    /// Unique per entry. Two kinds are derived, so devices that make them
    /// independently make the same entry: `open:<envelope id>` (what the
    /// envelope held before it had a journal) and `fix:<envelope id>:<stamp>`
    /// (an edit of `allocated` by a device that has no journal).
    pub id: String,
    pub delta: Amount,
    /// RFC3339.
    pub at: String,
    /// The income whose distribution made this entry: a back-reference for
    /// integrity checks only (spec S9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub income_ref: Option<String>,
}

impl EnvelopeMove {
    /// Id of the entry that carries what an envelope held before it had a journal.
    pub fn opening_id(envelope_id: &str) -> String {
        format!("open:{envelope_id}")
    }
}

impl Envelope {
    /// Sum of the journal.
    pub fn moves_sum(&self) -> Amount {
        self.moves
            .iter()
            .fold(Amount::ZERO, |sum, entry| sum + entry.delta)
    }

    /// Change the allocation by `delta`: the one way to do it. A zero change
    /// leaves no entry.
    pub fn record_move(&mut self, delta: Amount, at: &str) {
        if delta.is_zero() {
            return;
        }
        self.moves.push(EnvelopeMove {
            id: uuid::Uuid::new_v4().to_string(),
            delta,
            at: at.to_string(),
            income_ref: None,
        });
        self.allocated = self.moves_sum();
    }

    /// Bring the journal and `allocated` in line: an envelope that held money
    /// before it had a journal gets its opening entry (the same on every
    /// device, so nothing differs between them), otherwise `allocated` is
    /// re-derived from the journal. True when something changed.
    pub fn settle_moves(&mut self) -> bool {
        if self.moves.is_empty() {
            if self.allocated.is_zero() {
                return false;
            }
            self.moves.push(EnvelopeMove {
                id: EnvelopeMove::opening_id(&self.id),
                delta: self.allocated,
                at: self.created_at.clone(),
                income_ref: None,
            });
            return true;
        }
        let sum = self.moves_sum();
        let changed = sum != self.allocated;
        self.allocated = sum;
        changed
    }
}

/// An envelope: a named, earmarked part of one asset's balance in one store
/// ("vacation", "Taxes"). Nothing physically moves — the store still holds the
/// money; envelopes only mark how much of it is spoken for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Envelope {
    pub id: String,
    pub store_id: String,
    pub name: String,
    pub asset: AssetRef,
    /// How much is earmarked now, in `asset`. Always the sum of `moves` once
    /// any exist; it stays a stored field for readers (and older devices).
    pub allocated: Amount,
    /// The journal of changes to `allocated`: two devices topping up the same
    /// envelope both keep their entry, so the sum adds up. Written only
    /// through [`Envelope::record_move`].
    #[serde(default)]
    pub moves: Vec<EnvelopeMove>,
    /// What the envelope is filling up to, in `asset`.
    pub target: Option<Amount>,
    /// A goal whose progress is this envelope.
    pub goal_id: Option<String>,
    pub created_at: String,
}

/// Human text of a rejection, for errors and logs; the UI words its own.
pub fn describe_reject(reason: &RejectReason) -> String {
    match reason {
        RejectReason::InsufficientFunds {
            store_id,
            asset,
            required,
            available,
        } => format!(
            "store {store_id}: {available} {sym} of {required} {sym}",
            sym = asset.symbol
        ),
        RejectReason::CreditLimitExceeded {
            store_id,
            limit,
            required,
        } => format!("store {store_id}: credit limit {limit}, needed {required}"),
        RejectReason::Invalid { message } => message.clone(),
    }
}

/// A transaction from a template, dated `ts`; prices are left to the stamp.
/// It names the automation and the planned moment it was made for.
/// Used by `planning` (automations, daily budget) of the facade.
pub fn draft_to_transaction(
    draft: &TransactionDraft,
    automation_id: &str,
    planned_at: &str,
    ts: &str,
) -> Transaction {
    let mut tx = match draft.clone() {
        TransactionDraft::Topup(inner) => Transaction::Topup(inner),
        TransactionDraft::Payment(inner) => Transaction::Payment(inner),
        TransactionDraft::Transfer(inner) => Transaction::Transfer(inner),
        TransactionDraft::Convert(inner) => Transaction::Convert(inner),
    };
    let meta = tx.meta_mut();
    meta.id = uuid::Uuid::new_v4().to_string();
    meta.timestamp = ts.to_string();
    meta.origin = TxOrigin::Workflow {
        workflow_id: automation_id.to_string(),
        run_id: String::new(),
        planned_at: (!planned_at.is_empty()).then(|| planned_at.to_string()),
        planned_date: None,
        estimated: false,
        run_key: None,
    };
    for (_, stamp) in tx.stamps_mut() {
        *stamp = PriceStamp::default();
    }
    tx
}

#[cfg(test)]
mod repeat_tests {
    use super::*;

    fn secs(iso: &str) -> i64 {
        kopek_base::time::unix_secs(iso).unwrap_or_default()
    }

    fn monthly() -> ReminderRepeat {
        ReminderRepeat {
            every: 1,
            unit: RepeatUnit::Month,
        }
    }

    #[test]
    fn a_nine_oclock_reminder_stays_at_nine_across_a_dst_change() {
        let cal = Calendar::new("Europe/Berlin");
        // 09:00 CET on 15 March is 08:00Z; on 15 April (CEST) it is 07:00Z.
        let next = monthly().nth(&cal, secs("2026-03-15T08:00:00Z"), 1);
        assert_eq!(next, Some(secs("2026-04-15T07:00:00Z")));
        let daily = ReminderRepeat {
            every: 1,
            unit: RepeatUnit::Day,
        };
        // The night of the switch: 28 March 09:00 CET to 29 March 09:00 CEST.
        let next = daily.nth(&cal, secs("2026-03-28T08:00:00Z"), 1);
        assert_eq!(next, Some(secs("2026-03-29T07:00:00Z")));
    }

    #[test]
    fn the_31st_at_night_in_utc_plus_seven_stays_the_31st_and_clamps_to_the_month_end() {
        let cal = Calendar::new("Asia/Novosibirsk");
        // 31 Jan 03:00 local is 30 Jan 20:00Z.
        let anchor = secs("2026-01-30T20:00:00Z");
        assert_eq!(
            monthly().nth(&cal, anchor, 1),
            Some(secs("2026-02-27T20:00:00Z"))
        );
        assert_eq!(
            monthly().nth(&cal, anchor, 2),
            Some(secs("2026-03-30T20:00:00Z"))
        );
        assert_eq!(
            monthly().nth(&cal, anchor, 3),
            Some(secs("2026-04-29T20:00:00Z"))
        );
    }

    #[test]
    fn seconds_of_the_anchor_survive() {
        let cal = Calendar::new("UTC");
        let next = monthly().nth(&cal, secs("2026-01-05T07:30:15Z"), 1);
        assert_eq!(next, Some(secs("2026-02-05T07:30:15Z")));
    }
}
