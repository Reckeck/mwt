import { type Ref, computed, ref, watch } from 'vue'

import { defaultRatesFrom } from '@/shared/lib/utility-period'
import { samePrice } from '@/shared/lib/utility-rates'

export type RatesFromMode = 'next' | 'pick'

/**
 * «С какого месяца применить?» (Q93): asked when an existing item's tariff, formula, amount or rent changed. The new
 * price holds from that month on; earlier bills keep theirs, booked operations are never rewritten.
 */
export function useRatesFrom(
  item: () => UtilityItem | null | undefined,
  kind: () => UtilityKind,
  months: () => UtilityMonth[] | undefined,
  open: Ref<boolean>,
) {
  const mode = ref<RatesFromMode>('next')
  const fallback = computed(() => defaultRatesFrom(months() ?? [], new Date()))
  const picked = ref(fallback.value)
  watch(open, (isOpen) => {
    if (!isOpen) return
    mode.value = 'next'
    picked.value = fallback.value
  })
  const changed = computed(() => {
    const stored = item()
    return !!stored && Object.keys(stored.kind)[0] === Object.keys(kind())[0] && !samePrice(stored.kind, kind())
  })
  /** What the save sends: the month, or nothing when the price did not change. */
  const ratesFrom = computed(() =>
    changed.value ? (mode.value === 'pick' ? picked.value : fallback.value) : undefined,
  )
  return { mode, picked, fallback, changed, ratesFrom }
}

export type RatesFrom = ReturnType<typeof useRatesFrom>
