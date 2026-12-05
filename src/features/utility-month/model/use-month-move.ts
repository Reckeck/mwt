import { type Ref, computed, ref } from 'vue'
import { keepPreviousData, useQuery } from '@tanstack/vue-query'

import { call } from '@/shared/api/ipc'
import { firstError, integerInRange, required } from '@/shared/lib/form'

import { type MoveTyped, lastDayOf, moveDayOf } from '../lib/month-move'

/**
 * «Переезд в этом месяце» of the month sheet: the switch, the move day and the out / in readings of each meter.
 * A rent move made this month (`move_credit.month == period`) turns it on and gives the day (the new rent's start);
 * what the user picks over it wins until the month changes.
 */
export function useMonthMove(propertyId: () => string, period: Ref<string>, enabled: Ref<boolean>) {
  const items = useQuery({
    queryKey: ['utilities'],
    queryFn: () => call<UtilityItem[]>('list_utility_items'),
    enabled,
    placeholderData: keepPreviousData,
  })
  const rents = computed(() =>
    (items.data.value ?? []).filter((item) => item.property_id === propertyId() && 'housing' in item.kind),
  )
  /** The room the home moved into this month. */
  const moved = computed(() => rents.value.find((item) => item.move_credit?.month === period.value) ?? null)
  /** The rent the home lives in now, to move from. */
  const rent = computed(() => rents.value.find((item) => item.active) ?? null)
  const prefilledDay = computed(() => {
    const kind = moved.value?.kind
    return moveDayOf(kind && 'housing' in kind ? kind.housing.contract_from : null, period.value)
  })

  const pickedOn = ref<boolean | null>(null)
  const pickedDay = ref<number | null | undefined>(undefined)
  const on = computed({
    get: () => pickedOn.value ?? prefilledDay.value !== null,
    set: (value: boolean) => (pickedOn.value = value),
  })
  const day = computed({
    get: () => (pickedDay.value === undefined ? prefilledDay.value : pickedDay.value),
    set: (value: number | null) => (pickedDay.value = value),
  })
  const out = ref<Record<string, string>>({})
  const into = ref<Record<string, string>>({})
  const move = computed<MoveTyped | null>(() =>
    on.value ? { day: day.value, out: out.value, into: into.value } : null,
  )
  const reset = () => {
    pickedOn.value = null
    pickedDay.value = undefined
    out.value = {}
    into.value = {}
  }
  const dayError = () =>
    on.value
      ? firstError(
          required(day.value === null ? '' : String(day.value)),
          integerInRange(day.value === null ? '' : String(day.value), 2, lastDayOf(period.value)),
        )
      : null

  return {
    on,
    day,
    move,
    rent,
    moved,
    reset,
    dayError,
    setOut: (key: string, value: string) => (out.value = { ...out.value, [key]: value }),
    setInto: (key: string, value: string) => (into.value = { ...into.value, [key]: value }),
  }
}
