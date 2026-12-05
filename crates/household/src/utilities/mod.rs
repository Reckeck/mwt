//! Utilities (plan §7.5): metered bills (consumption × tariff), fixed ones
//! repeated from last time, and rent with a deposit in the first payment.
//! A bill becomes an ordinary "Pay" the user confirms in the form.
//!
//! Pure part of the area: the checks behind each write and the reads over a
//! document or a read context. The writes are the scenarios in
//! `usecases::household::utilities`. What was paid for an item is read through
//! `household::property_links`, which counts the same bills in the property's
//! year, so this module depends on it and not the other way round.

mod backdate;
mod bill;
mod formula;
mod formula_audit;
mod items;
mod month;
mod pay;
mod payments;
mod rates;
mod readings;
mod rent_company;
mod rent_move;
mod summary;
mod trend;
mod types;

pub use backdate::{
    BackdateContext, BackdateUtilityInput, BackdateUtilityResult, BackdateUtilityRow,
    plan_backdate_utility,
};
pub use bill::{utility_bill, utility_payment_draft};
pub use formula::{
    FormulaZoneReading, UtilityFormulaInput, UtilityFormulaPreview, preview_utility_formula,
};
pub use formula_audit::{AuditMonth, FitKind, FormulaAudit, FormulaFit, formula_audit};
pub use items::{
    payee_of, plan_create_utility, plan_delete_utility, plan_update_utility,
    plan_update_utility_from, utility_item, utility_items,
};
pub use month::{MonthReadings, monthly_readings, out_of_order_ids, readings_of};
pub use pay::{BillPlan, plan_pay_utility_bill};
pub use payments::{month_period, payment_month};
pub use readings::{
    ReadingInput, ReadingMove, ReadingNamer, plan_add_reading, plan_update_reading, require_reading,
};
pub use rent_company::{link_payments, unlinked_payment_ids};
pub use rent_move::{
    DEFAULT_CREDIT_FORMULA, RentMoveInput, RentMovePlan, RentMovePreview, plan_rent_move,
    preview_rent_move, retarget_rent_automation,
};
pub use summary::property_summary;
pub use trend::meter_trend;
pub use types::{
    MeterSplit, MoveSplitInput, PayUtilityBillInput, PayUtilityLine, PropertySummary, TREND_MONTHS,
    UtilityBill, UtilityBillLine, UtilityDraft, UtilityMonth, UtilityPaymentDraft, UtilityTrend,
    ZoneBillLine, ZoneMonth, ZoneReadingInput,
};
