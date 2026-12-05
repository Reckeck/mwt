import type { TourStep } from './tours.types.ts'

/** The tours of page 11 of the mockup: the regular payments, their utilities and the payments calendar. */
export const AUTOMATIONS_TOURS: Record<string, TourStep[]> = {
  // The calendar is the first view (Q116: the payments list moved to «Автоматизации»).
  'money-regular': [
    { target: 'regular-views', key: 'fewerPages.regularViews', side: 'bottom' },
    { target: 'payments-month', key: 'paymentsCalendar.tour.month', side: 'bottom' },
    { target: 'payments-days', key: 'paymentsCalendar.tour.days', side: 'top' },
  ],
  'money-utilities': [
    { target: 'utilities-bill', key: 'utilitiesScreen.tour.bill', side: 'bottom' },
    { target: 'utilities-open', key: 'propertyUtilities.tour.open', side: 'bottom' },
    // «Записать расход» in a row's menu.
    { target: 'utilities-open', key: 'utilityRecord.tour', side: 'bottom' },
    // Shown only while an item's sheet is open.
    { target: 'utility-delete', key: 'utilityDelete.tour', side: 'top' },
    // Q93b: «За прошлые месяцы…»; shown only while its sheet is open.
    { target: 'utility-backdate', key: 'utilityBackdate.tour', side: 'top' },
    // Bill-move C: «Сверка с формулой»; shown only while a meter's sheet is open.
    { target: 'utility-formula-audit', key: 'formulaAudit', side: 'top' },
  ],
  'money-payments-calendar': [
    { target: 'payments-month', key: 'paymentsCalendar.tour.month', side: 'bottom' },
    { target: 'payments-days', key: 'paymentsCalendar.tour.days', side: 'top' },
  ],
}
