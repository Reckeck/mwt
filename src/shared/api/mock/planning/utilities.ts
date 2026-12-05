/** Commands: utility items, meter readings, bills and payments. */

import { money } from './budget-calc'
import { mockStore } from '../tree'
import { mockPropertyYear } from '../property-links'
import { fail, iso, now, readings, remove, replace, utilities, uuid } from './state'
import type { PlanningMockContext } from './state'
import { backdateUtility, undoUtilityBackdate } from './utility-backdate'
import { billTotals, monthPeriod, payeeOf, paymentsOf, utilityTrend } from './utility-calc'
import { utilityFormulaAudit } from './utility-formula-audit'
import { meterBill, previewFormula } from './utility-formula'
import { firstPaymentOf, planRentMove } from './utility-move'
import { monthReadings, writeLineReadings } from './utility-split'
import { itemAt, nextRates } from '@/shared/lib/utility-rates'

/** The past payments of the rent item's home (rent and utilities) that name no company yet, once one is linked. */
function unlinkedRentPayments(id: string): Transaction[] {
  const item = utilities.find((entry) => entry.id === id)
  if (!item || !payeeOf(item)) return []
  return utilities
    .filter((entry) => entry.property_id === item.property_id)
    .flatMap((entry) => [...paymentsOf(entry).values()].flat())
    .filter((tx) => 'payment' in tx && !tx.payment.meta.contact_id)
}

/** Planning commands: Utility bills: items, meter readings, bills and payments. `undefined` when `cmd` is not one. */
export function planUtilities(
  cmd: string,
  args: Record<string, unknown> | undefined,
  ctx: PlanningMockContext,
  _settings: Settings,
): unknown {
  const body = args?.input as Record<string, unknown> | undefined
  const moved = planRentMove(cmd, args)
  if (moved !== undefined) return moved
  switch (cmd) {
    case 'list_utility_items':
      return utilities
    case 'create_utility_item': {
      const item: UtilityItem = { id: uuid(), ...(body as UtilityInput) }
      utilities.push(item)
      return item
    }
    case 'update_utility_item': {
      const input = body as UpdateUtilityInput
      const stored = utilities.find((entry) => entry.id === input.id) ?? fail('not found', 'MISSING')
      const rates = nextRates(stored, input.item.kind, input.rates_from ?? null)
      return replace(utilities, input.id, { ...input.item, rates: rates.length ? rates : undefined })
    }
    case 'get_rent_unlinked_payments':
      return unlinkedRentPayments(String(args?.id)).length
    case 'relink_rent_payments': {
      const item = utilities.find((entry) => entry.id === String(args?.id)) ?? fail('not found', 'MISSING')
      const contact = payeeOf(item)
      const loose = unlinkedRentPayments(item.id)
      for (const tx of loose) if (contact && 'payment' in tx) tx.payment.meta.contact_id = contact
      return contact ? loose.length : 0
    }
    case 'delete_utility_item':
      remove(utilities, String(args?.id))
      return {}
    case 'add_meter_reading': {
      const input = body as MeterReadingInput
      const reading: MeterReading = {
        id: uuid(),
        ...input,
        day: input.day ?? null,
        zone: input.zone ?? null,
        recorded_at: iso(now()),
      }
      const index = readings.findIndex(
        (entry) => entry.item_id === input.item_id && entry.period === input.period && entry.zone === reading.zone,
      )
      if (index >= 0) readings.splice(index, 1)
      readings.push(reading)
      return reading
    }
    case 'delete_meter_reading':
      remove(readings, String(args?.id))
      return {}
    case 'update_meter_reading': {
      const input = body as UpdateMeterReadingInput
      const reading = readings.find((entry) => entry.id === input.id) ?? fail('not found', 'MISSING')
      Object.assign(reading, { value: input.value, period: input.period, day: input.day ?? null })
      return reading
    }
    case 'get_utility_bill': {
      const propertyId = String(args?.propertyId ?? '')
      const period = String(args?.period ?? iso(now()).slice(0, 7))
      const property = ctx.stores.find((store) => store.id === propertyId)
      const payDay = property?.property?.utilities_pay_day ?? null
      const lines: UtilityBillLine[] = utilities
        .filter((item) => item.active && item.property_id === propertyId && !('housing' in item.kind))
        .map((item) => {
          const zones = 'metered' in item.kind ? item.kind.metered.zones : []
          const parts = (zones.length ? zones : [null]).map((zone) => monthReadings(item.id, period, zone))
          const sum = (key: 'previous' | 'current') =>
            parts.every((part) => part[key] !== null)
              ? String(parts.reduce((total, part) => total + Number(part[key]), 0))
              : null
          const [previous, current] = [sum('previous'), sum('current')]
          const fixed =
            'static' in item.kind ? item.kind.static.amount : 'housing' in item.kind ? item.kind.housing.amount : null
          const consumption = current !== null && previous !== null ? Number(current) - Number(previous) : null
          const first = fixed === null ? null : firstPaymentOf(item, period, fixed)
          const paid = (paymentsOf(item).get(period) ?? []).reduce(
            (sum, tx) => sum + ('payment' in tx ? Number(tx.payment.amount) : 0),
            0,
          )
          return {
            item,
            previous_reading: previous,
            reading: current,
            consumption: consumption === null ? null : String(consumption),
            amount:
              'metered' in item.kind
                ? consumption === null
                  ? null
                  : money(
                      meterBill(
                        itemAt(item, period),
                        parts.map((part) => ({
                          zone: part.zone,
                          previous: part.previous ?? '0',
                          current: part.current ?? '0',
                        })),
                      ),
                    )
                : (first?.amount ?? fixed),
            paid: money(paid),
            includes_deposit: false,
            credit: first?.credit ?? null,
            split: zones.length ? undefined : parts[0].split,
            zones: zones.map((zone, index) => ({
              zone,
              previous_reading: parts[index].previous,
              reading: parts[index].current,
            })),
            estimate:
              'metered' in item.kind && consumption === null
                ? (utilityTrend(item).forecast ?? utilityTrend(item).average)
                : null,
          }
        })
      const day = String(Math.min(payDay ?? now().getDate(), 28)).padStart(2, '0')
      return {
        property_id: propertyId,
        period,
        pay_day: payDay,
        due_at: `${period}-${day}T12:00:00Z`,
        lines,
        ...billTotals(lines, period),
      } satisfies UtilityBill
    }
    case 'pay_utility_bill': {
      const input = body as PayUtilityBillInput
      const saved: Transaction[] = []
      for (const line of input.lines) {
        const item = utilities.find((entry) => entry.id === line.item_id) ?? fail('not found', 'MISSING')
        writeLineReadings(line, item.id, input.period)
        const code = item.currency.toUpperCase()
        const ts = input.timestamp || `${input.period}-10T12:00:00Z`
        const tx = ctx.transactionFrom(
          {
            type: 'payment',
            common: {
              timestamp: ts,
              comment: item.name,
              categories: [item.category],
              flow_id: null,
              contact_id: payeeOf(item),
              price_usd: null,
              fx_override: null,
              price: null,
              price_currency: null,
            },
            store_id: item.store_id || input.store_id,
            asset: { symbol: code, name: code, coingecko_id: null, chain: 'fiat', contract: null },
            amount: line.amount,
            fee: null,
            to: null,
            details: { cash_breakdown: null, unit_price: null, network: null, tx_hash: null },
          } as TransactionInput,
          ts,
        )
        if ('payment' in tx) {
          tx.payment.meta.utility_item_id = item.id
          tx.payment.meta.period = monthPeriod(input.period)
        }
        ctx.transactions.push(tx)
        saved.push(tx)
      }
      return saved
    }
    case 'backdate_utility':
      return backdateUtility(body as BackdateUtilityInput, ctx)
    case 'undo_utility_backdate':
      return undoUtilityBackdate((args?.ids as string[]) ?? [], ctx)
    case 'get_property_summary': {
      const storeId = String(args?.storeId ?? '')
      const own = utilities.filter((item) => item.active && item.property_id === storeId)
      const monthly = own.reduce((sum, item) => sum + Number(utilityTrend(item).monthly), 0)
      const year = mockPropertyYear(storeId)
      const car = mockStore(storeId)?.property?.category === 'car'
      const summary: PropertySummary = {
        store_id: storeId,
        base_currency: 'usd',
        value_base: '0',
        debt_base: '0',
        equity_base: '0',
        utilities_month_base: String(monthly),
        loan_month_base: '0',
        monthly_cost_base: String(monthly),
        utility_count: own.length,
        rent_12m_base: money(year.rent),
        expenses_12m_base: money(year.expenses + monthly * 12),
        rent_yield_pct: null,
        ownership_month_base: car ? money((year.expenses + monthly * 12) / 12) : null,
        wear_12m_base: '0',
      }
      return summary
    }
    case 'preview_utility_formula':
      return previewFormula(body as UtilityFormulaInput)
    case 'utility_formula_audit':
      return utilityFormulaAudit(args?.itemId)
    case 'get_meter_trend': {
      const item = utilities.find((entry) => entry.id === args?.itemId) ?? fail('not found', 'MISSING')
      return utilityTrend(item)
    }
    case 'get_utility_payment_draft': {
      const item = utilities.find((entry) => entry.id === args?.itemId) ?? fail('not found', 'MISSING')
      const trend = utilityTrend(item)
      const period = String(args?.period ?? iso(now()).slice(0, 7))
      const first = firstPaymentOf(item, period, trend.monthly)
      const code = item.currency.toUpperCase()
      const tx = ctx.transactionFrom(
        {
          type: 'payment',
          common: {
            timestamp: null,
            comment: item.name,
            categories: [item.category],
            flow_id: null,
            contact_id: null,
            price_usd: null,
            fx_override: null,
            price: null,
            price_currency: null,
          },
          store_id: item.store_id ?? '',
          asset: { symbol: code, name: code, coingecko_id: null, chain: 'fiat', contract: null },
          amount: first.amount,
          fee: null,
          to: null,
          details: { cash_breakdown: null, unit_price: null, network: null, tx_hash: null },
        } as TransactionInput,
        iso(now()),
      )
      return {
        item_id: item.id,
        period,
        transaction: tx,
        consumption: null,
        includes_deposit: false,
        credit: first.credit,
      } satisfies UtilityPaymentDraft
    }
    default:
      return undefined
  }
}
