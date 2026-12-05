//! Tests of `household/` items that need the vault (`Session` and its fixtures). They moved
//! here from the `household` crate with their assertions unchanged so `household/` holds pure tests only
//! (crate-split T15). The files are named `<stem>_tests.rs`. The scenario support of the shared events tests
//! stays in `service/shared_events/testing.rs`, where the strangler map listed it.

mod analytics_tests;
mod attachments_cleanup_tests;
mod attachments_tests;
mod contacts_tests;
mod debts_tests;
mod ledger_tests;
mod losses_tests;
mod loyalty_tests;
mod property_links_tests;
mod purchases_tests;
mod relations_tests;
mod rent_contract_tests;
mod rent_move_tests;
mod root_tests;
mod settle_tests;
// The scenarios the shared events tests share.
#[path = "../service/shared_events/testing.rs"]
mod testing;
mod text_tests;
mod typed_contacts_tests;
mod utilities_tests;
mod utility_backdate_tests;
mod utility_formula_audit_tests;
mod utility_move_tests;
mod utility_paid_period_tests;
mod utility_rates_tests;
mod vehicle_tests;
