import { expect, test } from '../harness/app'

const CALL = `const { call } = await import('/src/shared/api/ipc.ts');`
const REFRESH = `const { queryClient } = await import('/src/app/providers/query/index.ts'); await queryClient.invalidateQueries();`
const AUDIT = '[data-overlay="utility-formula-audit"]'

// Owner 05.12: «формула выдавала меньше, чем я заплатил — какая формула была, чтобы сошлись деньги».
test('the audit lists the paid months against the formula and applies a fitted formula', async ({ app }) => {
  await app.unlock({ locale: 'ru' })
  const { propertyId, itemId } = await app.page.eval<{ propertyId: string; itemId: string }>(`${CALL}
    const { billPeriodOf, shiftPeriod } = await import('/src/shared/lib/utility-period.ts')
    const bill = billPeriodOf(new Date())
    const stores = await call('list_stores')
    const property = stores.find((entry) => entry.kind === 'property' && !entry.parent_id)
    const wallet = stores.find((entry) => entry.kind !== 'property' && !entry.archived)
    const item = await call('create_utility_item', { input: {
      name: 'Audit свет', active: true, kind: { metered: { unit: 'кВт·ч', tariff: '6', formula: null, zones: [] } },
      currency: 'usd', property_id: property.id, store_id: wallet.id, category: 'utilities',
    } })
    await call('add_meter_reading', { input: { item_id: item.id, value: '1000', period: shiftPeriod(bill, -3) } })
    // 100 kWh at 6 is 600, paid 650; 150 kWh is 900, paid 960: the bill is dearer than the tariff.
    const pay = (period, reading, amount) => call('pay_utility_bill', { input: {
      property_id: property.id, period, store_id: wallet.id, timestamp: new Date().toISOString(),
      lines: [{ item_id: item.id, amount, reading, reading_day: null, zone_readings: [], move_split: null }],
    } })
    await pay(shiftPeriod(bill, -2), '1100', '650')
    await pay(shiftPeriod(bill, -1), '1250', '960')
    ${REFRESH}
    return { propertyId: property.id, itemId: item.id }`)

  const openAudit = async (width: 1280 | 390) => {
    await app.at(`/stores/${propertyId}?item=${itemId}`, { width })
    await app.click('[data-utility-audit-open]')
    await app.waitFor(
      `return document.querySelectorAll('${AUDIT} [data-audit-month]').length === 2
        && document.querySelector('${AUDIT} [data-audit-fit]') !== null`,
      'the months and the fits',
    )
  }

  await openAudit(1280)
  expect(await app.text(`${AUDIT} [data-audit-current]`)).toContain('6')
  expect(await app.exists(`${AUDIT} [data-audit-fit-formula]`)).toBe(true)
  await app.screenshot('formula-audit-1280')
  await app.click(`${AUDIT} [data-audit-fit]:first-child [data-audit-apply]`)
  await app.waitFor(`return document.querySelector('[data-sonner-toast]') !== null`, 'the success toast')
  expect(await app.text('[data-sonner-toast]')).toContain('Формула записана')

  await openAudit(390)
  await app.screenshot('formula-audit-390')
})
