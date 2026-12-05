/**
 * `What's new`: what changed for the user, newest first. Shown once after an update (seen ids live in the app
 * settings), and kept in the learning centre. Every visible change of behaviour adds a point here — see the
 * `onboarding` skill. Texts: `whatsNew.<id>.title` and `whatsNew.<id>.<point>` in both locales.
 */
import type { WhatsNewEntry } from './whats-new.types'
// The extension lets tests/checks/onboarding.check.ts load this file.
import { WHATS_NEW_ACCOUNT_SETTINGS } from './whats-new.account-settings.ts'
import { WHATS_NEW_ARCHIVE } from './whats-new.archive.ts'
import { WHATS_NEW_AUTUMN } from './whats-new.autumn.ts'
import { WHATS_NEW_CATEGORIES } from './whats-new.categories.ts'
import { WHATS_NEW_CRYPTO_MODULE } from './whats-new.crypto-module.ts'
import { WHATS_NEW_CRYPTO_NETWORK } from './whats-new.crypto-network.ts'
import { WHATS_NEW_GOAL_SCREEN } from './whats-new.goal-screen.ts'
import { WHATS_NEW_ASSET_SCREEN } from './whats-new.asset-screen.ts'
import { WHATS_NEW_CAPITAL } from './whats-new.capital.ts'
import { WHATS_NEW_AUTOMATIONS } from './whats-new.automations.ts'
import { WHATS_NEW_NOVEMBER } from './whats-new.november.ts'
import { WHATS_NEW_SETTINGS } from './whats-new.settings.ts'
import { WHATS_NEW_QUICK_ADD } from './whats-new.quick-add.ts'
import { WHATS_NEW_CONTACTS } from './whats-new.contacts.ts'
import { WHATS_NEW_CHART_SPAN } from './whats-new.chart-span.ts'
import { WHATS_NEW_CONTEXT_MENU } from './whats-new.context-menu.ts'
import { WHATS_NEW_CALENDAR } from './whats-new.calendar.ts'
import { WHATS_NEW_ACCOUNT_PICKER } from './whats-new.account-picker.ts'
import { WHATS_NEW_ARCHIVED_SUBACCOUNTS } from './whats-new.archived-subaccounts.ts'
import { WHATS_NEW_NOTIFICATIONS_UI } from './whats-new.notifications-ui.ts'
import { WHATS_NEW_PROFILE } from './whats-new.profile.ts'
import { WHATS_NEW_PAIR_QR } from './whats-new.pair-qr.ts'
import { WHATS_NEW_BUDGET_ONE } from './whats-new.budget-one.ts'
import { WHATS_NEW_BUDGET_PAGE } from './whats-new.budget-page.ts'
import { WHATS_NEW_BUDGET_LIMITS } from './whats-new.budget-limits.ts'
import { WHATS_NEW_CATEGORY_PICKER } from './whats-new.category-picker.ts'
import { WHATS_NEW_CORE_GAPS } from './whats-new.core-gaps.ts'
import { WHATS_NEW_FEWER_PAGES_Q49 } from './whats-new.fewer-pages-q49.ts'
import { WHATS_NEW_HELP } from './whats-new.help.ts'
import { WHATS_NEW_ENTITY_LINKS } from './whats-new.entity-links.ts'
import { WHATS_NEW_DIALOGS } from './whats-new.dialogs.ts'
import { WHATS_NEW_Q58 } from './whats-new.q58.ts'
import { WHATS_NEW_RECONCILE_EDIT } from './whats-new.reconcile-edit.ts'
import { WHATS_NEW_BACKDATE } from './whats-new.backdate.ts'
import { WHATS_NEW_ACCOUNT_AUTOMATIONS } from './whats-new.account-automations.ts'
import { WHATS_NEW_EVENT_PEOPLE } from './whats-new.event-people.ts'
import { WHATS_NEW_LEFTOVERS_29 } from './whats-new.leftovers-29.ts'
import { WHATS_NEW_UTILITY_BACKDATE } from './whats-new.utility-backdate.ts'
import { WHATS_NEW_UTILITY_MONTH } from './whats-new.utility-month.ts'
import { WHATS_NEW_UTILITY_STATUS } from './whats-new.utility-status.ts'
import { WHATS_NEW_OPS_EXTRAS } from './whats-new.ops-extras.ts'
import { WHATS_NEW_SMALL_LOSSES } from './whats-new.small-losses.ts'
import { WHATS_NEW_UTILITY_RATES } from './whats-new.utility-rates.ts'
import { WHATS_NEW_OPS } from './whats-new.ops.ts'
import { WHATS_NEW_GROUP_ONLY } from './whats-new.group-only.ts'
import { WHATS_NEW_LEVELS } from './whats-new.levels.ts'
import { WHATS_NEW_ACCOUNT_OPERATION } from './whats-new.account-operation.ts'
import { WHATS_NEW_ACCOUNT_INLINE } from './whats-new.account-inline.ts'
import { WHATS_NEW_SALARY_BONUS } from './whats-new.salary-bonus.ts'
import { WHATS_NEW_QUICK_CURRENCY } from './whats-new.quick-currency.ts'
import { WHATS_NEW_MONEY_INPUT } from './whats-new.money-input.ts'
import { WHATS_NEW_PROPERTY_KINDS } from './whats-new.property-kinds.ts'
import { WHATS_NEW_PROPERTY_PURCHASE } from './whats-new.property-purchase.ts'
import { WHATS_NEW_PROPERTY_RENT } from './whats-new.property-rent.ts'
import { WHATS_NEW_DEPOSIT_CLOSE } from './whats-new.deposit-close.ts'
import { WHATS_NEW_DEPOSIT_TOPUP } from './whats-new.deposit-topup.ts'
import { WHATS_NEW_INTEREST_CHECK } from './whats-new.interest-check.ts'
import { WHATS_NEW_ACCOUNT_OPENING_DATE } from './whats-new.account-opening-date.ts'
import { WHATS_NEW_TRANSFER_CONTACT } from './whats-new.transfer-contact.ts'
import { WHATS_NEW_CHAIN_ATTACH } from './whats-new.chain-attach.ts'
import { WHATS_NEW_EXCHANGE_VIA } from './whats-new.exchange-via.ts'
import { WHATS_NEW_RECEIPT_AMOUNT } from './whats-new.receipt-amount.ts'
import { WHATS_NEW_CASHBACK_RULE } from './whats-new.cashback-rule.ts'
import { WHATS_NEW_CRYPTO_METHOD } from './whats-new.crypto-method.ts'
import { WHATS_NEW_CRYPTO_SCALE } from './whats-new.crypto-scale.ts'
import { WHATS_NEW_CRYPTO_TAX_ROWS } from './whats-new.crypto-tax-rows.ts'
import { WHATS_NEW_PURCHASE_TAX } from './whats-new.purchase-tax.ts'
import { WHATS_NEW_WITHHELD_TAX } from './whats-new.withheld-tax.ts'
import { WHATS_NEW_HOME_OPERATIONS } from './whats-new.home-operations.ts'
import { WHATS_NEW_RENT_CONTRACT } from './whats-new.rent-contract.ts'
import { WHATS_NEW_RENT_MOVE } from './whats-new.rent-move.ts'
import { WHATS_NEW_BILL_MOVE } from './whats-new.bill-move.ts'
import { WHATS_NEW_TX_ORIGIN } from './whats-new.tx-origin.ts'
import { WHATS_NEW_OCTOBER } from './whats-new.october.ts'
import { WHATS_NEW_AUTOMATIONS_MANAGER } from './whats-new.automations-manager.ts'
import { WHATS_NEW_BUDGET_NO_LIMITS } from './whats-new.budget-no-limits.ts'
import { WHATS_NEW_QUICK_SIMILAR } from './whats-new.quick-similar.ts'
import { WHATS_NEW_BOOK_SKIPPED } from './whats-new.book-skipped.ts'
import { WHATS_NEW_VAULT_PASSWORD_UI } from './whats-new.vault-password-ui.ts'
import { WHATS_NEW_EXCHANGE_SPLIT } from './whats-new.exchange-split.ts'
import { WHATS_NEW_REPORT_BASIS } from './whats-new.report-basis.ts'
import { WHATS_NEW_OPERATIONS_PERIOD } from './whats-new.operations-period.ts'
import { WHATS_NEW_CATEGORY_PERIOD_RULE } from './whats-new.category-period-rule.ts'
import { WHATS_NEW_TX_PERIOD } from './whats-new.tx-period.ts'
import { WHATS_NEW_INCOME_SPLIT } from './whats-new.income-split.ts'
import { WHATS_NEW_LINKED_INCOME } from './whats-new.linked-income.ts'
import { WHATS_NEW_HOME_LAYOUT } from './whats-new.home-layout.ts'
import { WHATS_NEW_PRICE_ALERT } from './whats-new.price-alert.ts'
import { WHATS_NEW_INCOME_CONFIRM } from './whats-new.income-confirm.ts'
import { WHATS_NEW_EXPECTED } from './whats-new.expected.ts'
import { WHATS_NEW_TAX_SETTINGS } from './whats-new.tax-settings.ts'
import { WHATS_NEW_BUSINESS_ACCOUNT } from './whats-new.business-account.ts'
import { WHATS_NEW_QUICK_BUSINESS } from './whats-new.quick-business.ts'
import { WHATS_NEW_TAX_BOARD } from './whats-new.tax-board.ts'
import { WHATS_NEW_IN_TRANSIT } from './whats-new.in-transit.ts'
import { WHATS_NEW_OP_PERIOD } from './whats-new.op-period.ts'
import { WHATS_NEW_KOPEK } from './whats-new.kopek.ts'
import { WHATS_NEW_VAULT_TRANSFER } from './whats-new.vault-transfer.ts'
import { WHATS_NEW_BYBIT_CONNECT } from './whats-new.bybit-connect.ts'
import { WHATS_NEW_FEWER_DUPS } from './whats-new.fewer-dups.ts'

export type { WhatsNewEntry, WhatsNewPoint } from './whats-new.types'

export const WHATS_NEW: WhatsNewEntry[] = [
  ...WHATS_NEW_UTILITY_STATUS,
  ...WHATS_NEW_LEVELS,
  ...WHATS_NEW_ACCOUNT_OPERATION,
  ...WHATS_NEW_FEWER_DUPS,
  ...WHATS_NEW_EVENT_PEOPLE,
  ...WHATS_NEW_KOPEK,
  ...WHATS_NEW_VAULT_TRANSFER,
  ...WHATS_NEW_BYBIT_CONNECT,
  ...WHATS_NEW_TAX_SETTINGS,
  ...WHATS_NEW_BUSINESS_ACCOUNT,
  ...WHATS_NEW_QUICK_BUSINESS,
  ...WHATS_NEW_TAX_BOARD,
  ...WHATS_NEW_EXPECTED,
  ...WHATS_NEW_INCOME_CONFIRM,
  ...WHATS_NEW_IN_TRANSIT,
  ...WHATS_NEW_PRICE_ALERT,
  ...WHATS_NEW_HOME_LAYOUT,
  ...WHATS_NEW_LINKED_INCOME,
  ...WHATS_NEW_INCOME_SPLIT,
  ...WHATS_NEW_TX_PERIOD,
  ...WHATS_NEW_CATEGORY_PERIOD_RULE,
  ...WHATS_NEW_OPERATIONS_PERIOD,
  ...WHATS_NEW_OP_PERIOD,
  ...WHATS_NEW_REPORT_BASIS,
  ...WHATS_NEW_ARCHIVED_SUBACCOUNTS,
  ...WHATS_NEW_EXCHANGE_SPLIT,
  ...WHATS_NEW_VAULT_PASSWORD_UI,
  ...WHATS_NEW_BOOK_SKIPPED,
  ...WHATS_NEW_QUICK_SIMILAR,
  ...WHATS_NEW_BUDGET_NO_LIMITS,
  ...WHATS_NEW_AUTOMATIONS_MANAGER,
  ...WHATS_NEW_INTEREST_CHECK,
  ...WHATS_NEW_TX_ORIGIN,
  ...WHATS_NEW_LEFTOVERS_29,
  ...WHATS_NEW_ACCOUNT_AUTOMATIONS,
  ...WHATS_NEW_DEPOSIT_TOPUP,
  ...WHATS_NEW_ACCOUNT_OPENING_DATE,
  ...WHATS_NEW_DEPOSIT_CLOSE,
  ...WHATS_NEW_PROPERTY_PURCHASE,
  ...WHATS_NEW_PROPERTY_RENT,
  ...WHATS_NEW_OPS_EXTRAS,
  ...WHATS_NEW_SMALL_LOSSES,
  ...WHATS_NEW_UTILITY_RATES,
  ...WHATS_NEW_UTILITY_BACKDATE,
  ...WHATS_NEW_UTILITY_MONTH,
  ...WHATS_NEW_EXCHANGE_VIA,
  ...WHATS_NEW_RECEIPT_AMOUNT,
  ...WHATS_NEW_CASHBACK_RULE,
  ...WHATS_NEW_PURCHASE_TAX,
  ...WHATS_NEW_CRYPTO_TAX_ROWS,
  ...WHATS_NEW_CRYPTO_SCALE,
  ...WHATS_NEW_CRYPTO_METHOD,
  ...WHATS_NEW_WITHHELD_TAX,
  ...WHATS_NEW_HOME_OPERATIONS,
  ...WHATS_NEW_RENT_CONTRACT,
  ...WHATS_NEW_RENT_MOVE,
  ...WHATS_NEW_BILL_MOVE,
  ...WHATS_NEW_CHAIN_ATTACH,
  ...WHATS_NEW_TRANSFER_CONTACT,
  ...WHATS_NEW_PROPERTY_KINDS,
  ...WHATS_NEW_ACCOUNT_INLINE,
  ...WHATS_NEW_QUICK_CURRENCY,
  ...WHATS_NEW_MONEY_INPUT,
  ...WHATS_NEW_BACKDATE,
  ...WHATS_NEW_GROUP_ONLY,
  ...WHATS_NEW_RECONCILE_EDIT,
  ...WHATS_NEW_SALARY_BONUS,
  ...WHATS_NEW_Q58,
  ...WHATS_NEW_DIALOGS,
  ...WHATS_NEW_ENTITY_LINKS,
  ...WHATS_NEW_HELP,
  ...WHATS_NEW_FEWER_PAGES_Q49,
  ...WHATS_NEW_CATEGORY_PICKER,
  ...WHATS_NEW_CORE_GAPS,
  ...WHATS_NEW_BUDGET_ONE,
  ...WHATS_NEW_BUDGET_PAGE,
  ...WHATS_NEW_NOTIFICATIONS_UI,
  ...WHATS_NEW_PAIR_QR,
  ...WHATS_NEW_PROFILE,
  ...WHATS_NEW_ACCOUNT_PICKER,
  ...WHATS_NEW_CALENDAR,
  ...WHATS_NEW_CRYPTO_MODULE,
  ...WHATS_NEW_CONTEXT_MENU,
  ...WHATS_NEW_CHART_SPAN,
  ...WHATS_NEW_CATEGORIES,
  ...WHATS_NEW_ACCOUNT_SETTINGS,
  ...WHATS_NEW_CONTACTS,
  ...WHATS_NEW_QUICK_ADD,
  ...WHATS_NEW_SETTINGS,
  ...WHATS_NEW_CAPITAL,
  ...WHATS_NEW_AUTOMATIONS,
  ...WHATS_NEW_ASSET_SCREEN,
  ...WHATS_NEW_GOAL_SCREEN,
  ...WHATS_NEW_BUDGET_LIMITS,
  ...WHATS_NEW_OPS,
  {
    id: 'opCard',
    date: '2026-11-27',
    points: [
      { key: 'card', route: 'transactions' },
      { key: 'edit', route: 'transactions' },
    ],
  },
  {
    id: 'home',
    date: '2026-11-26',
    points: [{ key: 'screen', route: 'dashboard' }],
  },
  {
    id: 'themes',
    date: '2026-11-26',
    points: [{ key: 'picker', route: 'settings:app' }],
  },
  ...WHATS_NEW_CRYPTO_NETWORK,
  ...WHATS_NEW_NOVEMBER,
  ...WHATS_NEW_OCTOBER,
  ...WHATS_NEW_AUTUMN,
  ...WHATS_NEW_ARCHIVE,
]
