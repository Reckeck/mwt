import { isPaid } from '@/features/utility-month'

/** What a home's item says about the month: settled, still to pay, or a meter not read. */
export type RowStatus =
  | { kind: 'paid'; amount: string; tx: Transaction | null }
  | { kind: 'due'; amount: string }
  | { kind: 'noReading'; estimate: string | null }

export interface MonthItemRow {
  line: UtilityBillLine
  status: RowStatus
}

/** The state of one line of the month's bill; `payments` are the transactions booked for it that month, oldest first. */
export function rowStatusOf(line: UtilityBillLine, payments: Transaction[]): RowStatus {
  if (isPaid(line)) return { kind: 'paid', amount: line.paid, tx: payments.at(-1) ?? null }
  if (line.amount === null) return { kind: 'noReading', estimate: line.estimate }
  return { kind: 'due', amount: line.amount }
}

/** What the month came to: paid so far, still to pay (a meter not read counts by its estimate, then `estimated`). */
export function monthTotals(rows: MonthItemRow[]) {
  let paid = 0
  let toPay = 0
  let estimated = false
  for (const { status } of rows) {
    if (status.kind === 'paid') paid += Number(status.amount)
    else if (status.kind === 'due') toPay += Number(status.amount)
    else if (status.kind === 'noReading') {
      estimated = true
      toPay += Number(status.estimate ?? 0)
    }
  }
  return { paid, toPay, estimated }
}
