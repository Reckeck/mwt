/** One field of «Показания»: a meter, or one zone of a multi-rate meter. */
export interface MeterField {
  key: string
  item: UtilityItem
  zone: string | null
  previous: string | null
  /** The reading already stored for the month, if any. */
  stored: string | null
  /** The last field of its meter: the meter's sum is written under it. */
  last: boolean
  /** The month was paid with a move: what the meter read before and after it (shown as already read). */
  split: MeterSplit | null
}

export const fieldKey = (itemId: string, zone: string | null) => `${itemId}|${zone ?? ''}`

/** The fields of a bill's meters, one per zone (or one per meter), in the bill's order. */
export function meterFields(lines: UtilityBillLine[]): MeterField[] {
  return lines.flatMap((line): MeterField[] => {
    if (!('metered' in line.item.kind)) return []
    if (!line.zones.length)
      return [
        {
          key: fieldKey(line.item.id, null),
          item: line.item,
          zone: null,
          previous: line.previous_reading,
          stored: line.reading,
          last: true,
          split: line.split ?? null,
        },
      ]
    return line.zones.map((zone, index) => ({
      key: fieldKey(line.item.id, zone.zone),
      item: line.item,
      zone: zone.zone,
      previous: zone.previous_reading,
      stored: zone.reading,
      last: index === line.zones.length - 1,
      split: null,
    }))
  })
}

/** What a typed reading used since the previous one; `null` while it is not a number at or above it. */
export function usedOf(previous: string | null, typed: string): number | null {
  const current = Number(typed)
  if (!typed.trim() || !Number.isFinite(current)) return null
  const before = previous === null ? 0 : Number(previous)
  return current >= before ? current - before : null
}

/** How far a month's sum is above the usual, in whole percent, once it is at least 20 % above. */
export function aboveUsualPct(amount: number | null, average: string | null): number | null {
  const usual = Number(average)
  if (amount === null || !(usual > 0)) return null
  const pct = Math.round((amount / usual - 1) * 100)
  return pct >= 20 ? pct : null
}
