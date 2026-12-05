import { type ComputedRef, type Ref, computed, ref } from 'vue'
import { keepPreviousData, useQueries } from '@tanstack/vue-query'

import { call } from '@/shared/api/ipc'
import { itemAt } from '@/shared/lib/utility-rates'

import { type MeterField, meterFields } from '../lib/meter-fields'
import { amountText, isPaid, readingsOf, usedByZone } from '../lib/month-calc'
import { type MoveTyped, moveSplitOf } from '../lib/month-move'
import type { MonthRowModel } from '../utility-month.types'

const moveInput = (split: MoveSplitInput | null) => (split ? { move_split: split } : {})

/**
 * The rows of the sheet from the month's bill: the readings typed so far, the amount each row prefills from them
 * (until it is typed by hand), the tick, and the payment that settled an item already.
 */
export function useMonthRows(
  bill: ComputedRef<UtilityBill | undefined>,
  trends: ComputedRef<Map<string, UtilityTrend | undefined>>,
  period: Ref<string>,
  enabled: Ref<boolean>,
  move: Ref<MoveTyped | null>,
) {
  const typed = ref<Record<string, string>>({})
  const amounts = ref<Record<string, string>>({})
  const ticks = ref<Record<string, boolean>>({})
  const reset = () => {
    typed.value = {}
    amounts.value = {}
    ticks.value = {}
  }

  const lines = computed(() => bill.value?.lines ?? [])
  const fieldsOf = (line: UtilityBillLine): MeterField[] => meterFields([line])
  const values = computed(() =>
    Object.fromEntries(
      lines.value.flatMap(fieldsOf).map((field) => [field.key, typed.value[field.key] ?? field.stored ?? '']),
    ),
  )

  const previews = useQueries({
    queries: computed(() =>
      lines.value.map((line) => {
        const priced = itemAt(line.item, period.value).kind
        const meter = 'metered' in priced ? priced.metered : null
        const fields = fieldsOf(line)
        const readings = meter ? readingsOf(fields, values.value, move.value) : null
        const input: UtilityFormulaInput = {
          tariff: meter?.tariff ?? '0',
          formula: meter?.formula ?? null,
          zones: meter?.zones ?? [],
          readings: readings ?? [],
          days: null,
          ...(fields.length === 1 ? moveInput(moveSplitOf(fields[0], move.value)) : {}),
        }
        return {
          queryKey: ['utility-formula-preview', input],
          queryFn: () => call<UtilityFormulaPreview>('preview_utility_formula', { input }),
          enabled: enabled.value && readings !== null,
          placeholderData: keepPreviousData,
        }
      }),
    ),
  })

  const rows = computed<MonthRowModel[]>(() =>
    lines.value.map((line, index) => {
      const fields = fieldsOf(line)
      const ready = fields.length ? usedByZone(fields, values.value, move.value) : null
      const previewed = previews.value[index]?.data?.amount
      const calculated = ready && previewed ? amountText(previewed) : null
      const id = line.item.id
      const paidTx =
        trends.value
          .get(id)
          ?.months.find((month) => month.period === period.value)
          ?.payments.at(-1) ?? null
      const state = isPaid(line) ? 'paid' : 'open'
      const prefill = fields.length
        ? (calculated ?? (line.amount ? amountText(line.amount) : ''))
        : amountText(line.amount ?? 0)
      const amount = amounts.value[id] ?? (prefill === '0' ? '' : prefill)
      return {
        line,
        state,
        fields,
        used: ready,
        calculated,
        amount,
        ticked: state === 'open' && (ticks.value[id] ?? Number(amount) > 0),
        paidTx,
      }
    }),
  )
  const open = computed(() => rows.value.filter((row) => row.state === 'open'))
  const chosen = computed(() => open.value.filter((row) => row.ticked && Number(row.amount) > 0))

  return {
    rows,
    open,
    chosen,
    values,
    reset,
    setReading: (key: string, value: string) => (typed.value = { ...typed.value, [key]: value }),
    setAmount: (id: string, value: string) => (amounts.value = { ...amounts.value, [id]: value }),
    setTick: (id: string, value: boolean) => (ticks.value = { ...ticks.value, [id]: value }),
  }
}
