export interface FormulaGap {
  /** Typed minus calculated, to the cent. */
  diff: number
  /** `diff` to the calculated amount, %. */
  pct: number
}

/** How far the typed amount of a meter went from what its formula gives; `null` while they agree or there is no formula sum. */
export function formulaGap(typed: string, calculated: string | null): FormulaGap | null {
  const paid = Number(typed)
  const formula = Number(calculated)
  if (calculated === null || typed.trim() === '' || !Number.isFinite(paid) || !Number.isFinite(formula) || formula <= 0)
    return null
  const diff = Math.round((paid - formula) * 100) / 100
  if (diff === 0) return null
  return { diff, pct: Math.round((diff / formula) * 1000) / 10 }
}
