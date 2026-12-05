/** `utility_formula_audit` for `pnpm dev`: the paid months of a meter and the formulas fitted to them, like `formula_audit.rs`. */

import { fail, utilities } from './state'
import { utilityTrend } from './utility-calc'

const MATCH_PCT = 1

const round = (value: number, places: number) => {
  const scale = 10 ** places
  return Math.round(value * scale) / scale
}
const text = (value: number) => String(round(value, 4))
const signed = (fee: number) => (fee < 0 ? ` - ${text(-fee)}` : ` + ${text(fee)}`)

interface Row {
  period: string
  used: number
  formula: number
  paid: number
}

function score(
  kind: FitKind,
  formula: string,
  params: Partial<FormulaFit>,
  rows: Row[],
  predict: (row: Row) => number,
) {
  let maxMiss = 0
  let maxPct = 0
  for (const row of rows) {
    const miss = Math.abs(row.paid - round(predict(row), 2))
    maxMiss = Math.max(maxMiss, miss)
    maxPct = Math.max(maxPct, round((miss / row.paid) * 100, 2))
  }
  return {
    kind,
    formula,
    tariff: null,
    fee: null,
    factor: null,
    ...params,
    max_miss: round(maxMiss, 2).toFixed(2),
    max_miss_pct: String(maxPct),
    matches: maxPct <= MATCH_PCT,
  } satisfies FormulaFit
}

/** `paid = tariff * used + fee` by least squares; needs two different usages. */
function leastSquares(rows: Row[]): { tariff: number; fee: number } | null {
  if (rows.every((row) => row.used === rows[0].used)) return null
  const count = rows.length
  const used = rows.reduce((sum, row) => sum + row.used, 0)
  const paid = rows.reduce((sum, row) => sum + row.paid, 0)
  const squares = rows.reduce((sum, row) => sum + row.used * row.used, 0)
  const products = rows.reduce((sum, row) => sum + row.used * row.paid, 0)
  const tariff = round((count * products - used * paid) / (count * squares - used * used), 4)
  return { tariff, fee: round((paid - tariff * used) / count, 2) }
}

function fitsOf(rows: Row[], current: string): FormulaFit[] {
  const used = rows.reduce((sum, row) => sum + row.used, 0)
  const paid = rows.reduce((sum, row) => sum + row.paid, 0)
  const billed = rows.reduce((sum, row) => sum + row.formula, 0)
  const fits: FormulaFit[] = []
  if (used > 0) {
    const tariff = round(paid / used, 4)
    fits.push(score('tariff', `${text(tariff)} * used`, { tariff: String(tariff) }, rows, (row) => row.used * tariff))
  }
  const line = leastSquares(rows)
  if (line)
    fits.push(
      score(
        'tariff_fee',
        `${text(line.tariff)} * used${signed(line.fee)}`,
        { tariff: String(line.tariff), fee: String(line.fee) },
        rows,
        (row) => row.used * line.tariff + line.fee,
      ),
    )
  if (billed > 0) {
    const factor = round(paid / billed, 4)
    fits.push(
      score(
        'factor',
        `(${current}) * ${text(factor)}`,
        { factor: String(factor) },
        rows,
        (row) => row.formula * factor,
      ),
    )
  }
  const fee = round((paid - billed) / rows.length, 2)
  fits.push(score('fee', `(${current})${signed(fee)}`, { fee: String(fee) }, rows, (row) => row.formula + fee))
  return fits.sort((left, right) => Number(left.max_miss) - Number(right.max_miss))
}

/** `utility_formula_audit`: only months with both readings and a payment. */
export function utilityFormulaAudit(itemId: unknown): FormulaAudit {
  const item = utilities.find((entry) => entry.id === itemId) ?? fail('not found', 'MISSING')
  const meter = 'metered' in item.kind ? item.kind.metered : fail('not a meter', 'INVALID_INPUT')
  const rows: Row[] = utilityTrend(item)
    .months.map((month) => ({
      period: month.period,
      used: Number(month.consumption),
      formula: Number(month.amount),
      paid: month.payments.reduce((sum, tx) => sum + ('payment' in tx ? Number(tx.payment.amount) : 0), 0),
      known: month.consumption !== null,
    }))
    .filter((row) => row.known && row.paid > 0)
  const months: AuditMonth[] = rows.map((row) => ({
    period: row.period,
    consumption: String(row.used),
    formula_amount: row.formula.toFixed(2),
    paid: row.paid.toFixed(2),
    diff: (row.paid - row.formula).toFixed(2),
    diff_pct: row.formula ? String(round(((row.paid - row.formula) / row.formula) * 100, 2)) : '0',
  }))
  const current = meter.formula?.trim() || 'tariff * used'
  return { months, fits: rows.length ? fitsOf(rows, current) : [], note_few_months: rows.length < 2 }
}
