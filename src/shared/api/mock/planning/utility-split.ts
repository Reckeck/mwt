/** A move inside a month's meter readings, like `segments` and `split_readings` in Rust. */

import { fail, iso, now, readings, uuid } from './state'

const dayKey = (entry: MeterReading) => entry.day ?? 99

/** A month's readings of one zone, oldest first. */
function monthOf(itemId: string, period: string, zone: string | null): MeterReading[] {
  return readings
    .filter((entry) => entry.item_id === itemId && entry.period === period && (entry.zone ?? null) === zone)
    .sort((left, right) => dayKey(left) - dayKey(right))
}

/** One zone's readings of `period`: the start, the end and, after a restart, what each meter used. */
export function monthReadings(itemId: string, period: string, zone: string | null) {
  const group = monthOf(itemId, period, zone)
  const before = readings
    .filter((entry) => entry.item_id === itemId && entry.period < period && (entry.zone ?? null) === zone)
    .sort((left, right) => left.period.localeCompare(right.period) || dayKey(left) - dayKey(right))
    .at(-1)
  const last = group.at(-1)
  if (!last) return { zone, previous: before?.value ?? null, current: null, split: undefined }
  const base = before ?? (group.length > 1 ? group[0] : undefined)
  if (!base || !group.some((entry) => entry.restart))
    return { zone, previous: base?.value ?? null, current: last.value, split: undefined }
  let segmentStart = Number(base.value)
  let tail = segmentStart
  let used = 0
  let out: number | undefined
  let outReading = 0
  let inReading = 0
  for (const entry of group.filter((reading) => reading.id !== base.id)) {
    if (entry.restart) {
      used += tail - segmentStart
      out = used
      outReading = tail
      inReading = Number(entry.value)
      segmentStart = Number(entry.value)
    }
    tail = Number(entry.value)
  }
  const restart = tail - segmentStart
  used += restart
  return {
    zone,
    previous: String(Number(last.value) - used),
    current: last.value,
    split:
      out === undefined
        ? undefined
        : {
            out: String(out),
            restart: String(restart),
            was: base.value,
            out_reading: String(outReading),
            in_reading: String(inReading),
          },
  }
}

/** The consumption of a one-rate meter after a move: (out − previous) + (current − in). */
export function splitPrevious(previous: string, current: string, split: MoveSplitInput | undefined): string {
  if (!split) return previous
  const used = Number(split.out_reading) - Number(previous) + (Number(current) - Number(split.in_reading))
  return String(Number(current) - used)
}

/** Writes the readings a bill line carries: the three of a move, else one per zone. */
export function writeLineReadings(line: PayUtilityLine, itemId: string, period: string) {
  const make = (value: string, day: number | null, zone: string | null, restart: boolean) => {
    const known = readings.findIndex(
      (entry) => entry.item_id === itemId && entry.period === period && entry.zone === zone && entry.day === day,
    )
    if (known >= 0) readings.splice(known, 1)
    readings.push({ id: uuid(), item_id: itemId, value, period, recorded_at: iso(now()), day, zone, restart })
  }
  const split = line.move_split
  if (split && line.reading) {
    const last = new Date(Date.UTC(Number(period.slice(0, 4)), Number(period.slice(5, 7)), 0)).getUTCDate()
    const end = line.reading_day ?? last
    if (split.day < 2 || split.day > last || end <= split.day) fail(`the move day ${split.day} is outside the month`)
    make(split.out_reading, split.day - 1, null, false)
    make(split.in_reading, split.day, null, true)
    make(line.reading, end, null, false)
    return
  }
  const typed = line.zone_readings.length
    ? line.zone_readings
    : line.reading
      ? [{ zone: null, reading: line.reading }]
      : []
  for (const { zone, reading } of typed) {
    const stored = readings.findIndex(
      (entry) => entry.item_id === itemId && entry.period === period && entry.zone === zone && !entry.restart,
    )
    if (stored >= 0) readings.splice(stored, 1)
    readings.push({
      id: uuid(),
      item_id: itemId,
      value: reading,
      period,
      recorded_at: iso(now()),
      day: line.reading_day ?? null,
      zone,
    })
  }
}
