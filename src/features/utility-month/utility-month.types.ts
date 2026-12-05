import type { MeterField } from './lib/meter-fields'

export interface UtilityMonthDialogProps {
  propertyId: string
  /** `YYYY-MM`: the month the sheet opens on (the bill month); the chips go six months back from it. */
  period: string
  /** `YYYY-MM`: the month picked on the home's page; the bill month when not given. */
  initial?: string
  /** Opens with the first reading field focused («Показания»). */
  focusReading?: boolean
}

/** One item of the home in the month sheet. */
export interface MonthRowModel {
  line: UtilityBillLine
  /** Paid already / still to pay. */
  state: 'paid' | 'open'
  fields: MeterField[]
  /** What the typed readings used per zone; `null` until they make a number. */
  used: number[] | null
  /** The meter's sum from the typed readings. */
  calculated: string | null
  amount: string
  ticked: boolean
  /** The payment that settled the item for the month. */
  paidTx: Transaction | null
}
