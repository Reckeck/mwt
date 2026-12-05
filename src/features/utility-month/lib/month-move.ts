import type { MeterField } from './meter-fields'

/** The readings typed for a move inside the month: the day and, per meter field, «при выезде» and «при въезде». */
export interface MoveTyped {
  /** The first day in the new room; `null` until picked. */
  day: number | null
  out: Record<string, string>
  into: Record<string, string>
}

/** The two readings of one meter around a move. */
export interface MoveReadings {
  out: string
  into: string
}

const isNumber = (text: string) => text.trim() !== '' && Number.isFinite(Number(text))

/** Only a one-rate meter that does not hold a move yet takes part in one (zoned meters are out of scope). */
export const movable = (field: MeterField) => field.zone === null && field.split === null

/** The last day of a `YYYY-MM` month. */
export function lastDayOf(period: string): number {
  const [year, month] = period.split('-').map(Number)
  return new Date(year, month, 0).getDate()
}

/** The day to prefill: a rent's `contract_from` when it falls inside `period` and is not the first day, else `null`. */
export function moveDayOf(contractFrom: string | null | undefined, period: string): number | null {
  if (!contractFrom?.startsWith(`${period}-`)) return null
  const day = Number(contractFrom.slice(8, 10))
  return day >= 2 && day <= lastDayOf(period) ? day : null
}

/** What the typed move holds for `field`; `null` when there is no move or the meter does not take part. */
export function moveReadings(field: MeterField, move: MoveTyped | null): MoveReadings | null {
  if (!move || !movable(field)) return null
  return { out: move.out[field.key] ?? '', into: move.into[field.key] ?? '' }
}

/** The IPC input of a field's move; `null` until the day and both readings make numbers. */
export function moveSplitOf(field: MeterField, move: MoveTyped | null): MoveSplitInput | null {
  const readings = moveReadings(field, move)
  if (!move || !readings || move.day === null) return null
  if (!isNumber(readings.out) || !isNumber(readings.into)) return null
  return { day: move.day, out_reading: readings.out.trim(), in_reading: readings.into.trim() }
}

/** (out − previous) + (now − in); `null` while a reading is not a number or is below the one it follows. */
export function usedWithMove(previous: string | null, readings: MoveReadings, typedNow: string): number | null {
  if (!isNumber(readings.out) || !isNumber(readings.into) || !isNumber(typedNow)) return null
  const before = previous === null ? 0 : Number(previous)
  const out = Number(readings.out)
  const now = Number(typedNow)
  return out >= before && now >= Number(readings.into) ? out - before + (now - Number(readings.into)) : null
}
