// Owner Q100 (29.11): «Добавь жилью флаг: Аренда? Если да, то некоторые поля должны скрываться» and «Другое разве
// должно иметь адрес?». A rented flat has no purchase fields, its card reads «Аренда» and Capital does not grow;
// «Другое» has no address field.
import { expect, test, type App } from '../harness/app'

const IPC = `const { call } = await import('/src/shared/api/ipc.ts');`

async function openPropertyForm(app: App, width: 1280 | 390) {
  await app.at('/capital', { width })
  await app.click('[data-new-account]')
  await app.click('[data-new-account-kind="property"]')
  await app.waitFor(`return document.querySelector('[data-property-fields]') !== null`, 'the property fields')
}

/** Every top-level account's value in the base currency, summed. */
async function capital(app: App) {
  return app.page.eval<number>(`${IPC}
    return (await call('get_store_tree')).reduce((sum, node) => sum + Number(node.subtree_base), 0)`)
}

test('a rented flat has no purchase fields, its card reads «Аренда», Capital stays', async ({ app }) => {
  await app.unlock({ locale: 'ru' })
  const before = await capital(app)
  await openPropertyForm(app, 1280)
  await app.click('[data-property-kind="flat"]')
  await app.type('#new-account-name', 'Q100 rent')
  expect(await app.exists('#new-property-purchase-price')).toBe(true)
  await app.type('#new-property-purchase-price', '1000000')
  await app.click('[data-property-rented] [role="switch"]')
  await app.waitFor(`return document.querySelector('#new-property-purchase-price') === null`, 'the price hidden')
  expect(await app.exists('#new-property-purchased-at')).toBe(false)
  expect(await app.exists('[data-new-property-purchase]')).toBe(false)
  expect(await app.exists('#new-property-address')).toBe(true)
  expect(await app.exists('#new-property-pay-day')).toBe(true)
  await app.click('#new-property-pay-day')
  await app.waitFor(`return document.querySelector('[data-day-grid] [data-day="5"]') !== null`, 'the day grid')
  await app.click('[data-day-grid] [data-day="5"]')
  // Rent entered once (owner 05.12): the amount and its day are required, saving without them stops under the field.
  await app.click('[data-new-account-save]')
  await app.waitFor(
    `return document.querySelector('#new-property-rent[aria-invalid="true"]') !== null`,
    'the rent error',
  )
  await app.type('#new-property-rent', '45000')
  await app.click('#new-property-rent-day')
  await app.click('[data-day-grid] [data-day="5"]')
  await app.screenshot('q100-create-rented-1280')
  await app.click('[data-new-account-save]')
  await app.waitFor(`return document.querySelector('[data-new-property-next]') !== null`, 'the next step')

  const store = await app.page.eval<Store>(
    `${IPC} return (await call('list_stores')).find((row) => row.name === 'Q100 rent')`,
  )
  expect(store.property?.rented).toBe(true)
  expect(store.property?.purchase_price ?? null).toBeNull()
  expect(await capital(app)).toBeCloseTo(before, 2)

  await app.at(`/stores/${store.id}`, { width: 1280 })
  await app.waitFor(`return document.querySelector('[data-property-row="rented"]') !== null`, 'the rent row')
  expect(await app.exists('[data-property-row="purchase"]')).toBe(false)
  await app.page.eval(`document.querySelector('[data-property-row="rented"]').scrollIntoView({ block: 'center' })`)
  await app.screenshot('q100-card-rented-1280')
  await app.at(`/stores/${store.id}`, { width: 390 })
  await app.waitFor(`return document.querySelector('[data-property-row="rented"]') !== null`, 'the rent row (phone)')
  await app.page.eval(`document.querySelector('[data-property-row="rented"]').scrollIntoView({ block: 'center' })`)
  await app.screenshot('q100-card-rented-390')
  // Q100b «Пиши»: the header reads «Аренда», not «0 ₽».
  await app.at(`/stores/${store.id}`, { width: 1280 })
  await app.waitFor(`return document.querySelector('[data-account-figure-label]') !== null`, 'the «Аренда» figure')
  expect(
    await app.page.eval<string>(`return document.querySelector('[data-account-balance] .figure').textContent.trim()`),
  ).toBe('Аренда')
  // The rent item was created with the home: its row shows the rent and the day, and opens the item.
  await app.waitFor(
    `return document.querySelector('[data-property-row="rented"][data-rent-item]') !== null`,
    'the row shows the rent',
  )
  const row = await app.page.eval<string>(`return document.querySelector('[data-property-row="rented"]').textContent`)
  expect(row.replace(/\s+/g, ' ')).toMatch(/45 000.*5-го/)
  await app.screenshot('q100b-card-rent-item-1280')
  await app.click('[data-property-row="rented"]')
  await app.waitFor(
    `return document.querySelector('[data-overlay="utility"]') !== null && !location.search.includes('item=new')`,
    'the rent item opened',
  )
})

test('«Другое» has no address field', async ({ app }) => {
  await app.unlock()
  await openPropertyForm(app, 1280)
  await app.click('[data-property-kind="other"]')
  await app.waitFor(`return document.querySelector('#new-property-address') === null`, 'no address')
  expect(await app.exists('[data-property-rented]')).toBe(false)
  expect(await app.exists('#new-property-purchase-price')).toBe(true)
  await app.screenshot('q100-create-other-1280')
  await app.click('[data-property-kind="land"]')
  await app.waitFor(`return document.querySelector('#new-property-address') !== null`, 'land keeps the address')
  expect(await app.exists('[data-property-rented]')).toBe(false)
})
