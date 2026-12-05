import { expect, test } from '../harness/app'
import type { App } from '../harness/app'

const CALL = `const { call } = await import('/src/shared/api/ipc.ts');`
const REFRESH = `const { queryClient } = await import('/src/app/providers/query/index.ts'); await queryClient.invalidateQueries();`
const prepare = (periodCode: string) => `${CALL}
  const day = (offset) => new Date(Date.now() + offset * 86400000).toISOString().slice(0, 10)
  const stores = await call('list_stores')
  const property = stores.find((entry) => entry.kind === 'property' && !entry.parent_id)
  const wallet = stores.find((entry) => entry.kind !== 'property' && !entry.archived && !entry.parent_id)
  for (const old of (await call('list_utility_items')).filter((row) => row.property_id === property.id && 'housing' in row.kind)) await call('delete_utility_item', { id: old.id })
  const period = ${periodCode}
  const item = await call('create_utility_item', { input: { name: 'Номер 101', active: true, currency: 'thb', property_id: property.id, store_id: null, category: 'rent_mortgage',
    kind: { housing: { amount: '18000', deposit: '18000', due_day: 1, automation_id: null, contract_from: day(-300), contract_to: null, remind_days: 30, contact_id: null } } } })
  await call('pay_utility_bill', { input: { property_id: property.id, period, store_id: wallet.id, timestamp: null,
    lines: [{ item_id: item.id, amount: '18000', reading: null, reading_day: null, zone_readings: [] }] } })`
const PREPARE = `${prepare('day(0).slice(0, 7)')}\n${REFRESH}`

async function openDialog(app: App, propertyId: string, width: 1280 | 390) {
  await app.at(`/stores/${propertyId}`, { width, theme: 'dark' })
  await app.waitFor(`return document.querySelector('[data-rent-move]') !== null`, 'the move action')
  await app.page.eval(`document.querySelector('[data-rent-move]').scrollIntoView({ block: 'center' })`)
  await app.click('[data-rent-move]')
  await app.waitFor(`return document.querySelector('[data-rent-move-credit-value]') !== null`, 'the dialog')
  await app.waitFor(
    `return document.querySelector('[data-rent-move-credit-note]')?.textContent.includes('Неиспользованные')`,
    'the computed credit',
  )
}

test('moving to another room: the credit is shown live, the new room bills it once, the old one is finished', async ({
  app,
}) => {
  await app.unlock({ locale: 'ru' })
  const propertyId = await app.page.eval<string>(`${PREPARE}; return property.id`)

  const before = await app.page.eval<number>(`${CALL} return (await call('list_utility_items')).length`)
  await openDialog(app, propertyId, 1280)
  // Empty name: the error sits under the field and nothing is saved.
  await app.click('[data-form-dialog-submit]')
  await app.waitFor(`return document.querySelector('#rent-move-name[aria-invalid="true"]') !== null`, 'the name error')
  expect(await app.page.eval<number>(`${CALL} return (await call('list_utility_items')).length`)).toBe(before)

  await app.type('#rent-move-name', 'Номер 202')
  await app.type('#rent-move-amount', '25000')
  await app.waitFor(
    `return Number(document.querySelector('[data-rent-move-first]')?.textContent.replace(/[^0-9]/g, '')) > 0`,
    'the first payment',
  )
  // A formula the engine rejects shows under its field and stops the save.
  await app.type('#rent-move-formula', 'amount / nope')
  await app.waitFor(`return document.querySelector('[data-rent-move-credit-value]') !== null`, 'typed')
  await new Promise((done) => setTimeout(done, 800))
  await app.click('[data-form-dialog-submit]')
  await app.waitFor(
    `return document.querySelector('#rent-move-formula[aria-invalid="true"]') !== null`,
    'the formula error',
  )
  await app.type('#rent-move-formula', '')
  await app.screenshot('rent-move-dialog-1280')
  await app.click('[data-form-dialog-submit]')
  await app.waitFor(`return document.querySelector('[data-overlay="rent-move"]') === null`, 'the dialog closed')

  const items = await app.page.eval<UtilityItem[]>(`${CALL} return await call('list_utility_items')`)
  const old = items.find((row) => row.name === 'Номер 101')
  const room = items.find((row) => row.name === 'Номер 202')
  expect(old?.active).toBe(false)
  expect(room?.move_credit?.from_item).toBe(old?.id)
  expect(Number(room?.move_credit?.amount)).toBeGreaterThan(0)

  await app.waitFor(`return document.querySelector('[data-rent-moved-from]') !== null`, 'the moved-from line')
  await app.waitFor(`return document.querySelector('[data-rent-finished-row]') !== null`, 'the finished room')
  expect(await app.text('[data-rent-finished-row]')).toContain('Номер 101')
  expect(await app.text('[data-rent-moved-from]')).toContain('Переезд из «Номер 101»')
  await app.page.eval(`document.querySelector('[data-rent-card]').scrollIntoView({ block: 'center' })`)
  await app.screenshot('rent-move-card-1280')
})

test('a move can be typed by hand and is taken back by the undo', async ({ app }) => {
  await app.unlock({ locale: 'ru' })
  const propertyId = await app.page.eval<string>(`${PREPARE}; return property.id`)
  const before = await app.page.eval<number>(`${CALL} return (await call('list_utility_items')).length`)
  await openDialog(app, propertyId, 390)
  await app.type('#rent-move-name', 'Номер 303')
  await app.click('[data-rent-move-manual]')
  await app.waitFor(`return document.querySelector('#rent-move-credit') !== null`, 'the typed credit')
  await app.type('#rent-move-credit', '5000')
  await app.waitFor(
    `return document.querySelector('[data-rent-move-credit-value]').textContent.includes('5')`,
    'typed credit shown',
  )
  await app.screenshot('rent-move-dialog-390')
  await app.click('[data-form-dialog-submit]')
  await app.waitFor(`return document.querySelector('[data-overlay="rent-move"]') === null`, 'the dialog closed')
  const moved = await app.page.eval<UtilityItem>(
    `${CALL} return (await call('list_utility_items')).find((row) => row.name === 'Номер 303')`,
  )
  expect(Number(moved.move_credit?.amount)).toBe(5000)
  expect(moved.move_credit?.manual).toBe(true)
  await app.page.eval(`${CALL}
    const items = await call('list_utility_items')
    const created = items.find((row) => row.name === 'Номер 303')
    await call('undo_rent_move', { previous: items.find((row) => row.id === created.move_credit.from_item), newId: created.id })`)
  expect(await app.page.eval<number>(`${CALL} return (await call('list_utility_items')).length`)).toBe(before)
})

test("the month's bill leaves the rent out; the card shows where the room moved from", async ({ app }) => {
  await app.unlock({ locale: 'ru' })
  const BILL_MONTH = `(await import('/src/shared/lib/utility-period.ts')).billPeriodOf(new Date())`
  const { propertyId, month } = await app.page.eval<{ propertyId: string; month: string }>(`${prepare(BILL_MONTH)}
    await call('move_rent', { input: { item_id: item.id, move_date: period + '-11', new_name: 'Номер 404', amount: '25000', due_day: 1,
      deposit: '18000', contract_to: null, credit: null, credit_formula: null } })
    ${REFRESH}
    return { propertyId: property.id, month: period }`)
  await app.at(`/stores/${propertyId}`, { width: 1280, theme: 'dark' })
  await app.waitFor(`return document.querySelector('[data-rent-moved-from]') !== null`, 'the moved-from line')
  expect(await app.text('[data-rent-moved-from]')).toContain('Переезд из «Номер 101»')
  const rentRows = await app.page.eval<number>(`${CALL}
    const bill = await call('get_utility_bill', { propertyId: ${JSON.stringify(propertyId)}, period: ${JSON.stringify(month)} })
    return bill.lines.filter((line) => 'housing' in line.item.kind).length`)
  expect(rentRows).toBe(0)
})
