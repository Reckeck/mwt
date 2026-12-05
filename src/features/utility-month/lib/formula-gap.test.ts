import { describe, expect, it } from 'vitest'

import { formulaGap } from './formula-gap'

describe('formulaGap', () => {
  it('is the amount and the percent of the formula', () => {
    expect(formulaGap('1500', '1380')).toEqual({ diff: 120, pct: 8.7 })
    expect(formulaGap('1300', '1380')).toEqual({ diff: -80, pct: -5.8 })
  })

  it('is nothing when the amounts agree or one of them is missing', () => {
    expect(formulaGap('1380.00', '1380')).toBeNull()
    expect(formulaGap('', '1380')).toBeNull()
    expect(formulaGap('1500', null)).toBeNull()
    expect(formulaGap('1500', '0')).toBeNull()
  })
})
