import { describe, expect, it } from 'vitest'

import type { MeterField } from './meter-fields'
import { amountText, lastMonths, monthStatus, readingsOf, totalOf, usedByZone } from './month-calc'

const item = (name: string, kind: UtilityKind): UtilityItem => ({
  id: name,
  name,
  active: true,
  kind,
  currency: 'thb',
  property_id: 'flat',
  store_id: null,
  category: 'utilities',
})
const line = (name: string, paid: string, kind: UtilityKind): UtilityBillLine => ({
  item: item(name, kind),
  previous_reading: null,
  reading: null,
  consumption: null,
  amount: '100',
  paid,
  includes_deposit: false,
  credit: null,
  zones: [],
  estimate: null,
})
const bill = (lines: UtilityBillLine[]) => ({ lines }) as UtilityBill
const fixed: UtilityKind = { static: { amount: '100' } }
describe('monthStatus', () => {
  it('is paid when every line is paid, partly for some, none for no payment', () => {
    expect(monthStatus(bill([line('a', '5', fixed), line('b', '7', fixed)]))).toBe('paid')
    expect(monthStatus(bill([line('a', '5', fixed), line('b', '0', fixed)]))).toBe('partly')
    expect(monthStatus(bill([line('a', '0', fixed)]))).toBe('none')
    expect(monthStatus(undefined)).toBeNull()
  })
})

describe('lastMonths', () => {
  it('ends with the bill month and goes back over a year border', () => {
    expect(lastMonths('2026-02', 4)).toEqual(['2025-11', '2025-12', '2026-01', '2026-02'])
    expect(lastMonths('2026-11')).toHaveLength(6)
  })
})

describe('typed readings', () => {
  const zone = (key: string, previous: string): MeterField => ({
    key,
    item: item('light', fixed),
    zone: key,
    previous,
    stored: null,
    last: false,
    split: null,
  })
  const fields = [zone('day', '100'), zone('night', '50')]
  it('are ready only when every zone is at or above its previous', () => {
    expect(readingsOf(fields, { day: '146', night: '55' })?.map((entry) => entry.current)).toEqual(['146', '55'])
    expect(readingsOf(fields, { day: '146', night: '40' })).toBeNull()
    expect(readingsOf(fields, { day: '146' })).toBeNull()
  })
  it('give the use per zone', () => {
    expect(usedByZone(fields, { day: '146', night: '55' })).toEqual([46, 5])
  })
})

describe('amounts', () => {
  it('are rounded to cents and summed over the ticked rows', () => {
    expect(amountText(1306.5)).toBe('1306.5')
    expect(amountText('904.1000001')).toBe('904.1')
    expect(totalOf(['1306.5', '', '294'])).toBe(1600.5)
  })
})
