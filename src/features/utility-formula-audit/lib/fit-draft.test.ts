import { describe, expect, it } from 'vitest'

import { fitDraft } from './fit-draft'

const meter = {
  id: 'item-1',
  name: 'Свет',
  active: true,
  currency: 'thb',
  property_id: 'home',
  store_id: 'wallet',
  category: 'utilities',
  kind: { metered: { unit: 'кВт·ч', tariff: '6', formula: null, zones: [] } },
} as unknown as UtilityItem

describe('fitDraft', () => {
  it('replaces the formula and keeps the rest of the meter', () => {
    const draft = fitDraft(meter, '6.5 * used')
    expect(draft?.kind).toEqual({ metered: { unit: 'кВт·ч', tariff: '6', formula: '6.5 * used', zones: [] } })
    expect(draft).toMatchObject({ name: 'Свет', property_id: 'home', store_id: 'wallet' })
  })

  it('has no draft for an item that is not a meter', () => {
    expect(fitDraft({ ...meter, kind: { static: { amount: '10' } } } as unknown as UtilityItem, '1')).toBeNull()
  })
})
