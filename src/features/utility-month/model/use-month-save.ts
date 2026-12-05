import { type Ref, computed } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { useI18n } from 'vue-i18n'

import { call } from '@/shared/api/ipc'

import type { MeterField } from '../lib/meter-fields'
import { type MoveTyped, moveReadings, moveSplitOf } from '../lib/month-move'
import type { MonthRowModel, UtilityMonthDialogProps } from '../utility-month.types'
import type { useMonthRows } from './use-month-rows'
import { invalidateVaultData } from '@/shared/lib/vault-data'

export interface SaveContext {
  props: UtilityMonthDialogProps
  period: Ref<string>
  /** `YYYY-MM-DD`. */
  date: Ref<string>
  storeId: Ref<string>
  state: ReturnType<typeof useMonthRows>
  trends: Ref<Map<string, UtilityTrend | undefined>>
  /** The move typed in the sheet; `null` while the switch is off. */
  move: Ref<MoveTyped | null>
}

/** The two ways out of the month sheet: the typed readings alone, or the ticked rows paid with their readings. */
export function useMonthSave(context: SaveContext) {
  const { t } = useI18n()
  const queryClient = useQueryClient()
  const { state, period, move } = context

  /** A field's typed reading that is new or different from the stored one; a meter in the move is paid with it only. */
  const changed = (rows: MonthRowModel[]): MeterField[] =>
    rows
      .flatMap((row) => row.fields)
      .filter(
        (field) =>
          !moveReadings(field, move.value) &&
          (state.values.value[field.key] ?? '').trim() &&
          state.values.value[field.key] !== field.stored,
      )

  /** The month's stored reading of a field, to correct it rather than add a second one. */
  function storedId(field: MeterField): string | null {
    const month = context.trends.value.get(field.item.id)?.months.find((entry) => entry.period === period.value)
    return month?.readings.filter((reading) => (reading.zone ?? null) === field.zone).at(-1)?.id ?? null
  }

  async function saveReadings(fields: MeterField[]) {
    for (const field of fields) {
      const value = state.values.value[field.key].trim()
      const id = field.stored === null ? null : storedId(field)
      if (id)
        await call('update_meter_reading', {
          input: { id, value, period: period.value, day: null } satisfies UpdateMeterReadingInput,
        })
      else
        await call('add_meter_reading', {
          input: {
            item_id: field.item.id,
            value,
            period: period.value,
            day: null,
            zone: field.zone,
          } satisfies MeterReadingInput,
        })
    }
    return fields.length
  }

  function lineOf(row: MonthRowModel): PayUtilityLine {
    const split = row.fields.length === 1 ? moveSplitOf(row.fields[0], move.value) : null
    if (split)
      return {
        item_id: row.line.item.id,
        amount: row.amount,
        reading: state.values.value[row.fields[0].key].trim(),
        reading_day: null,
        zone_readings: [],
        move_split: split,
      }
    const typed = changed([row])
    const single = typed.length === 1 && typed[0].zone === null
    return {
      item_id: row.line.item.id,
      amount: row.amount,
      reading: single ? state.values.value[typed[0].key].trim() : null,
      reading_day: null,
      zone_readings: single
        ? []
        : typed.map((field) => ({ zone: field.zone ?? '', reading: state.values.value[field.key].trim() })),
    }
  }

  const refresh = () => {
    void invalidateVaultData(queryClient)
  }

  const saveOnly = useMutation({
    mutationFn: () => saveReadings(changed(state.open.value)),
    onSuccess: refresh,
    meta: { error: 'utilities.readingFailed', success: 'utilitiesScreen.readings.saved' },
  })

  const pay = useMutation({
    mutationFn: async () => {
      const ticked = new Set(state.chosen.value)
      await saveReadings(changed(state.open.value.filter((row) => !ticked.has(row))))
      return call<Transaction[]>('pay_utility_bill', {
        input: {
          property_id: context.props.propertyId,
          period: period.value,
          store_id: context.storeId.value,
          timestamp: new Date(`${context.date.value}T12:00:00`).toISOString(),
          lines: state.chosen.value.map(lineOf),
        } satisfies PayUtilityBillInput,
      })
    },
    onSuccess: refresh,
    meta: {
      error: 'utilityBill.failed',
      success: (data) => t('utilityBill.paid', { count: (data as Transaction[]).length }),
    },
  })

  /** The message under a meter's readings: below the previous one, missing around a move, or the new meter below its start. */
  function readingError(field: MeterField): string | null {
    const typed = (state.values.value[field.key] ?? '').trim()
    const moved = moveReadings(field, move.value)
    if (!moved)
      return typed && !(Number(typed) >= Number(field.previous ?? 0))
        ? t('utilitiesScreen.readings.belowPrevious')
        : null
    const out = moved.out.trim()
    const into = moved.into.trim()
    if (!typed && !out && !into) return null
    if (!typed || !out || !into) return t('validation.required')
    if (!(Number(out) >= Number(field.previous ?? 0))) return t('utilitiesScreen.readings.belowPrevious')
    return Number(typed) >= Number(into) ? null : t('utilityMonth.belowMoveIn')
  }

  const readingErrors = computed(() =>
    Object.fromEntries(state.rows.value.flatMap((row) => row.fields).map((field) => [field.key, readingError(field)])),
  )

  return { saveOnly, pay, readingErrors }
}
