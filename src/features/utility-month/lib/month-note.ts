import { formatQuantity } from '@/shared/lib/format'
import { type SumPart, composeSums } from '@/shared/lib/money-parts'
import { itemAt } from '@/shared/lib/utility-rates'

type T = (key: string, values?: Record<string, unknown>) => string

export interface NoteInput {
  line: UtilityBillLine
  period: string
  /** What the typed readings used, per zone; `null` until they make a number. */
  used: number[] | null
  /** The meter's sum from the typed readings, once worked out. */
  calculated: string | null
}

/**
 * The line under an item's amount: «201 кВт·ч × 6,50 = 1 306,50 ฿», «как в прошлый раз». The sums come as parts, so the row draws them as `<Money>`.
 */
export function monthNote(input: NoteInput, t: T): SumPart[] {
  const { mark, parts } = composeSums()
  const money = (value: string | number) =>
    mark({ amount: String(value), currency: input.line.item.currency, decimals: Number(value) % 1 ? 2 : 0 })
  return parts(noteText(input, t, money))
}

function noteText(input: NoteInput, t: T, money: (value: string | number) => string): string {
  const { line, period, used, calculated } = input
  const { kind } = line.item
  if (!('metered' in kind)) return t('utilitiesScreen.billSheet.asLastTime')
  if (calculated === null || used === null)
    return line.estimate
      ? t('utilitiesScreen.billSheet.unreadAbout', { amount: money(line.estimate) })
      : t('utilityMonth.typeReading')
  const priced = itemAt(line.item, period).kind
  const { unit, tariff, formula, zones } = 'metered' in priced ? priced.metered : kind.metered
  if (formula) return t('utilityMonth.byFormula', { amount: money(calculated) })
  const total = `${formatQuantity(
    used.reduce((sum, value) => sum + value, 0),
    3,
  )} ${unit}`
  const head = zones.length > 1 ? `${used.map((value) => formatQuantity(value, 3)).join(' + ')} = ` : ''
  return `${head}${total} × ${money(tariff)} = ${money(calculated)}`
}
