import { describe, expect, it } from 'vitest'

import { defaultRatesFrom } from './utility-period'

const month = (period: string, paid: boolean) => ({ period, payments: paid ? [{} as Transaction] : [] })

describe('defaultRatesFrom', () => {
  it('is the month after the last booked bill', () => {
    expect(
      defaultRatesFrom(
        [month('2026-08', true), month('2026-09', true), month('2026-10', false)],
        new Date(2026, 10, 29),
      ),
    ).toBe('2026-10')
  })

  it('is the bill on screen when nothing is booked', () => {
    expect(defaultRatesFrom([month('2026-09', false)], new Date(2026, 10, 29))).toBe('2026-10')
  })
})
