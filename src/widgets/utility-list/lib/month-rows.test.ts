import { describe, expect, it } from 'vitest'

import { type MonthItemRow, monthTotals, rowStatusOf } from './month-rows'

const base = { currency: 'rub', property_id: 'flat', store_id: null, category: 'utilities', active: true }
const line = (id: string, kind: UtilityItem['kind'], over: Partial<UtilityBillLine> = {}) =>
  ({
    item: { ...base, id, name: id, kind } as UtilityItem,
    previous_reading: null,
    reading: null,
    consumption: null,
    amount: null,
    paid: '0',
    includes_deposit: false,
    zones: [],
    estimate: null,
    ...over,
  }) as UtilityBillLine
const meter = { metered: { unit: 'kWh', tariff: '6', formula: null, zones: [] } } as UtilityItem['kind']
const fixed = { static: { amount: '700' } } as UtilityItem['kind']
const payment = { payment: { amount: '700' } } as unknown as Transaction

describe('rowStatusOf', () => {
  it('paid: the amount paid and the last payment of the month', () => {
    expect(rowStatusOf(line('a', fixed, { amount: '700', paid: '650' }), [payment])).toEqual({
      kind: 'paid',
      amount: '650',
      tx: payment,
    })
  })

  it('paid without a payment at hand has no operation to open', () => {
    expect(rowStatusOf(line('a', fixed, { paid: '5' }), [])).toMatchObject({ kind: 'paid', tx: null })
  })

  it('due: a sum is known and nothing is paid', () => {
    expect(rowStatusOf(line('a', fixed, { amount: '700' }), [])).toEqual({ kind: 'due', amount: '700' })
    expect(rowStatusOf(line('m', meter, { amount: '1306.5' }), [])).toEqual({ kind: 'due', amount: '1306.5' })
  })

  it('no reading: a meter without a sum, with its estimate', () => {
    expect(rowStatusOf(line('m', meter, { estimate: '1270' }), [])).toEqual({ kind: 'noReading', estimate: '1270' })
  })
})

describe('monthTotals', () => {
  it('adds paid and to pay', () => {
    const rows: MonthItemRow[] = [
      { line: line('a', fixed), status: { kind: 'paid', amount: '700', tx: null } },
      { line: line('b', fixed), status: { kind: 'due', amount: '294' } },
    ]
    expect(monthTotals(rows)).toEqual({ paid: 700, toPay: 294, estimated: false })
  })

  it('a meter not read counts by its estimate and makes the total approximate', () => {
    const rows: MonthItemRow[] = [
      { line: line('a', meter), status: { kind: 'noReading', estimate: '1270' } },
      { line: line('b', meter), status: { kind: 'noReading', estimate: null } },
    ]
    expect(monthTotals(rows)).toEqual({ paid: 0, toPay: 1270, estimated: true })
  })
})
