import { type MaybeRefOrGetter, computed, toValue } from 'vue'
import { useQuery } from '@tanstack/vue-query'

import { isPaid } from '@/features/utility-month'
import { call } from '@/shared/api/ipc'
import { useStoreTree } from '@/shared/api/queries'
import { keepPreviousFor } from '@/shared/lib/query'
import { flattenStoreTree } from '@/shared/lib/store-tree'
import { billDueDate, billPeriodOf } from '@/shared/lib/utility-period'

/**
 * The property whose bills are shown: the one asked for (`?property=`), else the
 * first property with an active bill item. Empty while loading or with none.
 */
export function useUtilityProperty(asked?: MaybeRefOrGetter<string | undefined>) {
  const tree = useStoreTree()
  const items = useQuery({ queryKey: ['utilities'], queryFn: () => call<UtilityItem[]>('list_utility_items') })
  const properties = computed(() => {
    const withBills = new Set((items.data.value ?? []).filter((item) => item.active).map((item) => item.property_id))
    return flattenStoreTree(tree.data.value ?? [])
      .map((node) => node.store)
      .filter((store) => store.kind === 'property' && !store.archived && withBills.has(store.id))
  })
  const property = computed(() => {
    const wanted = toValue(asked)
    return properties.value.find((store) => store.id === wanted) ?? properties.value[0] ?? null
  })
  /** Any property at all: where a first item goes when none has bills yet. */
  const anyProperty = computed(
    () =>
      flattenStoreTree(tree.data.value ?? []).find((node) => node.store.kind === 'property' && !node.store.archived)
        ?.store ?? null,
  )
  const pending = computed(() => tree.isPending.value || items.isPending.value)
  return { tree, items, properties, property, anyProperty, pending }
}

/**
 * What the bill card reads for one property: the bill of the month before today and
 * whether it is all paid, with its due day.
 */
export function useUtilityOverview(asked?: MaybeRefOrGetter<string | undefined>) {
  const { tree, items, property } = useUtilityProperty(asked)
  const propertyId = computed(() => property.value?.id ?? '')
  const period = billPeriodOf(new Date())

  const bill = useQuery({
    queryKey: computed(() => ['utility-bill', propertyId.value, period]),
    queryFn: () => call<UtilityBill>('get_utility_bill', { propertyId: propertyId.value, period }),
    enabled: computed(() => Boolean(propertyId.value)),
    placeholderData: keepPreviousFor(propertyId),
  })
  const due = computed(() => billDueDate(period, bill.data.value?.pay_day ?? null))
  /** Nothing of the bill is left to pay: every line already has its payment. */
  const paid = computed(() => {
    const lines = bill.data.value?.lines ?? []
    return lines.length > 0 && lines.every(isPaid)
  })
  const currency = computed(() => bill.data.value?.lines[0]?.item.currency ?? '')
  const pending = computed(() => tree.isPending.value || items.isPending.value)

  return {
    property,
    propertyId,
    period,
    bill,
    due,
    paid,
    currency,
    pending,
    items,
  }
}

export type UtilityOverview = ReturnType<typeof useUtilityOverview>
