import { AUTOMATIONS_TOURS } from './tours.automations.ts'
import { CATEGORIES_TOURS } from './tours.categories.ts'
import { OPERATIONS_TOURS, OPERATIONS_VIEW_TOURS } from './tours.operations.ts'
import { DOCUMENT_TOURS } from './tours.documents.ts'
import { DIALOG_TOURS } from './tours.dialogs.ts'
import { SETTINGS_TOURS } from './tours.settings.ts'
import { TAX_TOURS } from './tours.taxes.ts'
import type { TourStep } from './tours.types.ts'

export type { TourStep } from './tours.types.ts'

/**
 * Tours by route name. Steps whose element is not on the screen are skipped. A screen rebuilt in W4 has its
 * tour back; the rest are in `PLACEHOLDER_ROUTES` until their W4 task brings the screen and its tour back
 * (the `check-onboarding` gate reads both, see the `onboarding` skill).
 */
/** The Budget page's steps, top to bottom: the month, the reading, the five buttons, then the blocks. */
const MONTH_STEPS: TourStep[] = [
  { target: 'budget-month', key: 'budgetScreen.month', side: 'bottom' },
  { target: 'basis-switch', key: 'reportBasis.switch', side: 'bottom' },
  { target: 'budget-bar', key: 'budgetPage.bar', side: 'bottom' },
  { target: 'budget-figures', key: 'money.monthLeft', side: 'bottom' },
  { target: 'budget-todo', key: 'budgetPage.todo', side: 'top' },
  { target: 'budget-categories', key: 'budgetPage.cat', side: 'top' },
  { target: 'budget-structure', key: 'budgetPage.structure', side: 'top' },
  { target: 'budget-days', key: 'budgetPage.days', side: 'top' },
  { target: 'budget-where', key: 'budgetPage.where', side: 'top' },
]

export const TOURS: Record<string, TourStep[]> = {
  ...DIALOG_TOURS,
  ...OPERATIONS_TOURS,
  ...AUTOMATIONS_TOURS,
  ...SETTINGS_TOURS,
  ...TAX_TOURS,
  ...CATEGORIES_TOURS,
  // v3.4 «Запланировано и в пути».
  planned: [{ target: 'planned-filter', key: 'planned.filter', side: 'bottom' }],
  ...DOCUMENT_TOURS,
  // Home: the figures, the to-dos, where the money went; then the shell around it.
  dashboard: [
    { target: 'home-figures', key: 'dashboard.figures', side: 'bottom' },
    { target: 'home-customize', key: 'dashboard.customize', side: 'bottom' },
    // Only while a regular income waits on «разложить как обычно?».
    { target: 'home-income-ask', key: 'dashboard.incomeAsk', side: 'bottom' },
    // First run only: the sandbox with sample data.
    { target: 'home-sandbox', key: 'dashboard.sandbox', side: 'top' },
    { target: 'home-tasks', key: 'dashboard.tasks', side: 'top' },
    { target: 'home-expected', key: 'home.expected', side: 'top' },
    { target: 'home-changes', key: 'dashboard.changes', side: 'top' },
    // Only on a phone.
    { target: 'bottom-nav', key: 'dashboard.bottomNav', side: 'top' },
    { target: 'quick-add', key: 'dashboard.quickAdd', side: 'bottom' },
    // Shown while an exchange is open in quick add (Q125).
    { target: 'exchange-parts', key: 'quickAdd.exchangeParts', side: 'top' },
    // An income or an expense in quick add: the template chips and «Шаблоны» (B14, BQ11).
    { target: 'quick-templates', key: 'quickAdd.templates', side: 'bottom' },
    { target: 'quick-period', key: 'quickAdd.period', side: 'top' },
    // A period over several months: «Разнести по месяцам» (B6).
    { target: 'quick-spread', key: 'quickAdd.spread', side: 'top' },
    // A new income: «Разложить по счетам», in parts or distributed (B9).
    { target: 'quick-split', key: 'quickAdd.split', side: 'top' },
    // v3.4: the date's «Деньги в пути» and the other states of money not here yet.
    { target: 'quick-in-transit', key: 'quickAdd.inTransit', side: 'top' },
    // An expense: «По чеку» under «Ещё» (receipt-tax-cashback M1).
    { target: 'receipt-amount', key: 'quickAdd.receipt', side: 'top' },
    { target: 'cashback-chip', key: 'quickAdd.cashbackChip', side: 'top' },
    { target: 'command-palette', key: 'dashboard.palette', side: 'bottom' },
    { target: 'open-settings', key: 'dashboard.settings', side: 'right' },
    { target: 'profile-trigger', key: 'dashboard.contextMenu', side: 'bottom' },
  ],
  wallet: [
    // «Счёт · История остатка · Выписка» (Q49): the account's views on one page.
    { target: 'wallet-views', key: 'walletViews.switch', side: 'bottom' },
    { target: 'account-actions', key: 'wallet.actions', side: 'bottom' },
    { target: 'expected-around', key: 'wallet.expected', side: 'top' },
    // Q61: «⋯» of «Основной» turns the own balance off; shown only on an account with sub-accounts.
    { target: 'account-own-balance', key: 'wallet.ownBalance', side: 'bottom' },
    // Q69: a savings account, deposit or ПДС — its interest.
    { target: 'account-deposit', key: 'wallet.deposit', side: 'top' },
    { target: 'deposit-close', key: 'wallet.depositClose', side: 'top' },
    { target: 'deposit-return', key: 'wallet.depositReturn', side: 'top' },
    // Q74, Q75: a car's mileage and service, a home's utilities, a property's «Объект».
    { target: 'account-vehicle', key: 'propertyPage.vehicle', side: 'top' },
    { target: 'account-utilities', key: 'propertyPage.utilities', side: 'top' },
    { target: 'account-property', key: 'propertyPage.property', side: 'top' },
    // Q94: the purchase row opens its operation.
    { target: 'account-property-purchase', key: 'propertyPage.purchase', side: 'top' },
    // Q100: a rented home has «Аренда» in place of the purchase.
    { target: 'account-property-rent', key: 'propertyPage.rent', side: 'top' },
    // U4/U5: the rent's contract, its pages and its company.
    { target: 'rent-contract', key: 'propertyPage.rentContract', side: 'top' },
    { target: 'rent-move', key: 'propertyPage.rentMove', side: 'top' },
    { target: 'rent-pay', key: 'propertyPage.rentPay', side: 'top' },
    // Q68: the settings sit on the page in place of «О счёте» and its sheet.
    { target: 'account-settings-general', key: 'wallet.inlineSettings', side: 'top' },
    // An exchange wallet: the Bybit key, the last import and «Импортировать сейчас».
    { target: 'account-exchange', key: 'wallet.exchange', side: 'top' },
    { target: 'account-settings-loyalty', key: 'loyaltyEdit.tour', side: 'top' },
    { target: 'account-settings-terms', key: 'wallet.terms', side: 'top' },
    // Q110: the payout day, shown while «Начислять проценты сами» is on.
    { target: 'account-interest-day', key: 'wallet.interestDay', side: 'top' },
    { target: 'account-partial-withdrawal', key: 'wallet.partialWithdrawal', side: 'top' },
    { target: 'account-settings-accounting', key: 'walletSettings.accounting', side: 'top' },
    { target: 'cashback-rule', key: 'walletSettings.cashbackRule', side: 'top' },
    { target: 'account-settings-asset-class', key: 'assetClassEdit.tour', side: 'top' },
    // Q103, Q128: the account's own automations, the automations manager's list by group; a row opens its editor.
    { target: 'account-automations', key: 'automationsManager.account', side: 'top' },
    { target: 'account-settings-own-balance', key: 'walletSettings.ownBalance', side: 'top' },
    { target: 'account-settings-danger', key: 'wallet.danger', side: 'top' },
  ],
  // The balance history: the range switch and the chart, a day under the finger shows its balance.
  'wallet-history': [
    { target: 'account-history', key: 'wallet.history', side: 'bottom' },
    { target: 'chart-span', key: 'chartSpan.drag', side: 'bottom' },
  ],
  // The statement: a bar picks the month, the days below and «Сохранить выписку».
  'wallet-statement': [{ target: 'account-statement', key: 'wallet.statement', side: 'bottom' }],
  // «Капитал» (Q37): the capital and its chart, what it is made of by class, then «Добавить счёт».
  'money-wealth': [
    { target: 'wealth-head', key: 'money.wealthHead', side: 'bottom' },
    // A drag across the chart picks a span (`chart-span`).
    { target: 'chart-span', key: 'chartSpan.drag', side: 'bottom' },
    { target: 'capital-classes', key: 'capital.classes', side: 'top' },
    { target: 'capital-transit', key: 'capital.transit', side: 'top' },
    { target: 'capital-add', key: 'capital.add', side: 'bottom' },
  ],
  // «Крипто»: the coins of every account and «Ещё».
  'capital-crypto': [{ target: 'capital-crypto', key: 'capital.crypto', side: 'bottom' }],
  // A crypto screen while the module is hidden: what it is, the raise or «Включить» (owner, Q17).
  'crypto-module': [{ target: 'crypto-module', key: 'cryptoModule.screen', side: 'bottom' }],
  // An address of the advanced level, «Бизнес» or «Имущество» while it is off: what it is, the switch (spec app-levels D2).
  'area-off': [{ target: 'area-off', key: 'areaOff.screen', side: 'bottom' }],
  'crypto-positions': [
    { target: 'defi-list', key: 'defi.list', side: 'top' },
    { target: 'defi-net', key: 'defi.net', side: 'bottom' },
    { target: 'defi-fees', key: 'defi.fees', side: 'top' },
    { target: 'defi-yield', key: 'defi.yield', side: 'top' },
  ],
  'capital-asset': [
    { target: 'asset-hero', key: 'assetScreen.hero', side: 'bottom' },
    { target: 'asset-places', key: 'assetScreen.places', side: 'top' },
    { target: 'asset-price', key: 'assetScreen.price', side: 'top' },
    { target: 'asset-alerts', key: 'assetScreen.alerts', side: 'top' },
  ],
  'capital-position': [
    { target: 'position-hero', key: 'positionScreen.hero', side: 'bottom' },
    { target: 'position-breakdown', key: 'positionScreen.breakdown', side: 'top' },
  ],
  // «Темп месяца»: the pool burning down, other ways to spend the rest, the days as a heat map.
  'money-pace': [
    { target: 'pace-chart', key: 'budgetPace.chart', side: 'bottom' },
    { target: 'pace-scenarios', key: 'budgetPace.scenarios', side: 'top' },
    { target: 'pace-days', key: 'budgetPace.days', side: 'top' },
  ],
  // A category's month: the burn-up, the limit's actions, six months, its operations.
  'money-category': [
    { target: 'basis-switch', key: 'reportBasis.switch', side: 'bottom' },
    { target: 'category-chart', key: 'budgetCategory.chart', side: 'bottom' },
    { target: 'category-actions', key: 'budgetCategory.actions', side: 'bottom' },
    { target: 'category-months', key: 'budgetCategory.months', side: 'top' },
    { target: 'category-operations', key: 'budgetCategory.operations', side: 'top' },
  ],
  // A goal: the projection, the pills, the forecast, the money that came in.
  'money-goal': [
    { target: 'goal-hero', key: 'goalScreen.hero', side: 'bottom' },
    { target: 'goal-actions', key: 'goalScreen.actions', side: 'bottom' },
    { target: 'goal-forecast', key: 'goalScreen.forecast', side: 'top' },
    { target: 'goal-history', key: 'goalScreen.history', side: 'top' },
  ],
  // «Куда делись»: the month's split, the directions, the moves to own wallets.
  'money-where': [
    { target: 'basis-switch', key: 'reportBasis.switch', side: 'bottom' },
    { target: 'where-summary', key: 'budgetWhere.summary', side: 'bottom' },
    { target: 'where-lines', key: 'budgetWhere.lines', side: 'top' },
    { target: 'where-moved', key: 'budgetWhere.moved', side: 'top' },
  ],
  // «Отчёты»: the five tabs, then the chosen report.
  'money-reports': [
    { target: 'reports-tabs', key: 'budgetReports.tabs', side: 'bottom' },
    { target: 'reports-body', key: 'budgetReports.body', side: 'top' },
  ],
  // «Люди»: the actions in the head, the summary line, the balances (a click opens the person), the events, the debts.
  contacts: [
    { target: 'people-split', key: 'peopleScreen.split', side: 'bottom' },
    { target: 'people-totals', key: 'peopleScreen.totals', side: 'bottom' },
    { target: 'people-balances', key: 'peopleScreen.balances', side: 'top' },
    // A debt row's «⋯»: «Напомнить через неделю» while the person owes you (owner 28.11).
    { target: 'debt-row-more', key: 'peopleScreen.rowMore', side: 'left' },
    { target: 'people-events', key: 'peopleScreen.events', side: 'top' },
    // The debts joined «Люди» (Q33): month by month, then who has owed longest; the contacts are the other view.
    { target: 'debts-months', key: 'peopleScreen.months', side: 'top' },
    { target: 'debts-longest', key: 'peopleScreen.longest', side: 'top' },
    { target: 'people-views', key: 'fewerPages.peopleViews', side: 'bottom' },
  ],
  // A person: the debt with its month and the way to record a repayment or remind, the operations with them.
  'people-contact': [
    { target: 'contact-debt', key: 'peopleScreen.debt', side: 'bottom' },
    { target: 'contact-turnover', key: 'peopleScreen.turnover.tour', side: 'top' },
    { target: 'contact-history', key: 'peopleScreen.history', side: 'top' },
    { target: 'contact-requisites', key: 'peopleScreen.requisites', side: 'top' },
    { target: 'contact-documents', key: 'peopleScreen.documents', side: 'top' },
    // Shown only while the contact's sheet is open.
    { target: 'contact-archive', key: 'contactEditor.archiveTour', side: 'top' },
  ],
  // A company's requisites version by version.
  'people-contact-requisites': [{ target: 'requisites-history', key: 'requisitesHistory.list', side: 'bottom' }],
  'contacts-list': [
    { target: 'contacts-filter', key: 'peopleScreen.filter', side: 'bottom' },
    { target: 'contacts-layout', key: 'contactsGroups.layout', side: 'bottom' },
    { target: 'contacts-groups', key: 'peopleScreen.groups', side: 'top' },
    { target: 'contacts-import', key: 'contactImport.button', side: 'bottom' },
  ],
  // A shared event: the box opens «Итог», the tabs, who pays whom with the payments, everyone's share.
  'money-together-event': [
    { target: 'event-hero', key: 'eventScreen.hero', side: 'bottom' },
    { target: 'event-tabs', key: 'eventScreen.tabs', side: 'bottom' },
    { target: 'event-people-edit', key: 'eventScreen.people', side: 'bottom' },
  ],
  'money-together': [
    { target: 'events-new', key: 'eventScreen.newEvent', side: 'bottom' },
    { target: 'events-list', key: 'eventScreen.events', side: 'top' },
  ],
  money: MONTH_STEPS,
  // Before a vault is open: the sandbox.
  unlock: [
    { target: 'unlock-receive', key: 'unlock.receive', side: 'top' },
    { target: 'unlock-sandbox', key: 'unlock.sandbox', side: 'top' },
  ],
}

/** Routes whose body is the shared placeholder until the W4 task that rebuilds the screen (spec D14). */
const PLACEHOLDER_ROUTES: string[] = []

/** Routes that show another route's tour: a saved workflow opens the same editor as a new one. */
export const TOUR_ALIASES: Record<string, string> = {
  'workflow-edit': 'workflow-new',
}

/** Routes with no tour, and why (the `check-onboarding` gate reads this). */
export const TOURLESS_ROUTES: Record<string, string> = {
  ...Object.fromEntries(
    PLACEHOLDER_ROUTES.map((route) => [
      route,
      'The shared route placeholder: the W4 task that rebuilds the screen brings its tour back.',
    ]),
  ),
  'workflow-edit': 'The same editor as workflow-new; it shows that tour (TOUR_ALIASES).',
}

/**
 * Pages whose sub-pages became views of them (Q33, the old routes are gone): the query key that names the view, and the
 * tour each view shows. The tour ids keep the old route names, so the tours already seen stay seen.
 */
export const VIEW_TOURS: Record<string, { key: string; tours: Record<string, string> }> = {
  contacts: { key: 'view', tours: { contacts: 'contacts-list' } },
  wallet: {
    key: 'view',
    tours: { history: 'wallet-history', statement: 'wallet-statement' },
  },
  transactions: {
    key: 'view',
    tours: OPERATIONS_VIEW_TOURS,
  },
  'money-regular': {
    key: 'view',
    tours: { calendar: 'money-payments-calendar', utilities: 'money-utilities', reminders: 'automations-reminders' },
  },
  settings: {
    key: 'section',
    tours: {
      security: 'settings-security',
      backups: 'settings-backups',
      sync: 'settings-sync',
      'sync-history': 'settings-sync-history',
      notifications: 'settings-notifications',
      device: 'settings-device',
      sources: 'settings-sources',
      documents: 'settings-documents',
    },
  },
}

/** Tour ids that belong to a view of a page rather than to a route (`check-onboarding` accepts them as routes). */
export const VIEW_TOUR_IDS: ReadonlySet<string> = new Set(
  Object.values(VIEW_TOURS).flatMap((views) => Object.values(views.tours)),
)

/** The tour a route shows; a page's view (`?section=`, `?view=`) shows its own. */
export function tourIdOf(routeName: string, query: Record<string, unknown> = {}): string {
  const views = VIEW_TOURS[routeName]
  const view = views ? query[views.key] : undefined
  if (views && typeof view === 'string' && views.tours[view]) return views.tours[view]
  return TOUR_ALIASES[routeName] ?? routeName
}
