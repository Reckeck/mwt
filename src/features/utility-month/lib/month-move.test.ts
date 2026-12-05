import { describe, expect, it } from 'vitest'

import type { MeterField } from './meter-fields'
import { usedByZone } from './month-calc'
import { lastDayOf, moveDayOf, moveSplitOf, usedWithMove } from './month-move'

const field = (over: Partial<MeterField> = {}): MeterField => ({
  key: 'power|',
  item: {} as UtilityItem,
  zone: null,
  previous: '100',
  stored: null,
  last: true,
  split: null,
  ...over,
})
const move = { day: 12, out: { 'power|': '130' }, into: { 'power|': '500' } }

describe('a move inside the month', () => {
  it('uses (out - was) + (now - in)', () => {
    expect(usedWithMove('100', { out: '130', into: '500' }, '520')).toBe(50)
    expect(usedByZone([field()], { 'power|': '520' }, move)).toEqual([50])
  })

  it('waits for every reading and refuses one below the reading it follows', () => {
    expect(usedWithMove('100', { out: '', into: '500' }, '520')).toBeNull()
    expect(usedWithMove('100', { out: '90', into: '500' }, '520')).toBeNull()
    expect(usedWithMove('100', { out: '130', into: '500' }, '499')).toBeNull()
    expect(usedByZone([field()], { 'power|': '520' }, { ...move, day: null })).toBeNull()
  })

  it('builds the IPC input only for a one-rate meter that holds no move yet', () => {
    expect(moveSplitOf(field(), move)).toEqual({ day: 12, out_reading: '130', in_reading: '500' })
    expect(moveSplitOf(field({ zone: 'day' }), move)).toBeNull()
    expect(moveSplitOf(field({ split: {} as MeterSplit }), move)).toBeNull()
    expect(moveSplitOf(field(), null)).toBeNull()
  })

  it('keeps the plain reading without a move', () => {
    expect(usedByZone([field()], { 'power|': '120' }, null)).toEqual([20])
  })

  it('takes the day of the new rent inside the month, 2..last', () => {
    expect(lastDayOf('2026-02')).toBe(28)
    expect(moveDayOf('2026-12-12', '2026-12')).toBe(12)
    expect(moveDayOf('2026-12-01', '2026-12')).toBeNull()
    expect(moveDayOf('2026-11-12', '2026-12')).toBeNull()
    expect(moveDayOf(null, '2026-12')).toBeNull()
  })
})
