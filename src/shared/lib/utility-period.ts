/**
 * The month a utility bill is for. Bills are paid a month late: in November for
 * October, so the bill on screen is the one of the month before today.
 */
export function billPeriodOf(today: Date): string {
  const month = new Date(today.getFullYear(), today.getMonth() - 1, 1)
  return `${month.getFullYear()}-${String(month.getMonth() + 1).padStart(2, '0')}`
}

/** `YYYY-MM` moved by `offset` months. */
export function shiftPeriod(period: string, offset: number): string {
  const [year, month] = period.split('-').map(Number)
  const moved = new Date(year, month - 1 + offset, 1)
  return `${moved.getFullYear()}-${String(moved.getMonth() + 1).padStart(2, '0')}`
}

/**
 * The day the bill of `period` is due: the property's pay day of the month after
 * it, kept inside a short month (the 31st of a 30-day month is its 30th).
 * `null` when the property names no pay day.
 */
export function billDueDate(period: string, payDay: number | null): string | null {
  if (!payDay) return null
  const next = shiftPeriod(period, 1)
  const [year, month] = next.split('-').map(Number)
  const last = new Date(year, month, 0).getDate()
  return `${next}-${String(Math.min(payDay, last)).padStart(2, '0')}`
}

/**
 * The month a changed price holds from by default (Q93): the next bill not booked yet — the month after the last one
 * with a payment, else the bill on screen now.
 */
export function defaultRatesFrom(months: Pick<UtilityMonth, 'period' | 'payments'>[], today: Date): string {
  const lastPaid = months.filter((month) => month.payments.length > 0).at(-1)?.period
  return lastPaid ? shiftPeriod(lastPaid, 1) : billPeriodOf(today)
}
