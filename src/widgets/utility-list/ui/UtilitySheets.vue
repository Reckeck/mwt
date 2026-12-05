<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'

import { RentMoveDialog } from '@/features/rent-move'
import { FormulaAuditDialog } from '@/features/utility-formula-audit'
import { UtilityMonthDialog } from '@/features/utility-month'
import { BackdateUtilityDialog, UtilityDialog } from '@/features/utility-edit'
import { call } from '@/shared/api/ipc'
import { useHeldWhileClosed } from '@/shared/lib/close-reset'
import { billPeriodOf } from '@/shared/lib/utility-period'

import ContractFields from './ContractFields.vue'
import UtilityHistoryDialog from './UtilityHistoryDialog.vue'

/**
 * The sheets of «Коммунальные» and of a home's page (Q74), opened by the address so «Назад» closes them: `?bill=1` the
 * month sheet (`?bill=YYYY-MM`: on that month), `?meter=1` the same sheet with the first reading focused (`?meter=YYYY-MM`
 * likewise), `?history=1` the meters' history, `?item=<id>` an item and `?item=new` a new one (`&kind=housing`: a rent),
 * `?backdate=<id>` an item's past months (Q93b).
 */
const props = defineProps<{ propertyId: string }>()
const route = useRoute()
const router = useRouter()
const period = billPeriodOf(new Date())
const MONTH = /^\d{4}-(0[1-9]|1[0-2])$/

const without = (key: string) =>
  void router.replace({ query: { ...route.query, [key]: undefined, ...(key === 'item' ? { kind: undefined } : {}) } })
function flag(key: string) {
  return computed({
    get: () => route.query[key] !== undefined,
    set: (open: boolean) => {
      if (!open && route.query[key] !== undefined) without(key)
    },
  })
}
const meterOpen = flag('meter')
const billOpen = flag('bill')
/** One sheet for «Показания» and «Оплатить»: either address opens it, closing drops both. */
const monthOpen = computed({
  get: () => meterOpen.value || billOpen.value,
  set: (open: boolean) => {
    if (!open) void router.replace({ query: { ...route.query, meter: undefined, bill: undefined } })
  },
})
/** `?bill=2026-10` / `?meter=2026-10` open the sheet on that month; `=1` is the bill month. */
const askedMonth = computed(() => {
  const value = route.query.bill ?? route.query.meter
  return typeof value === 'string' && MONTH.test(value) ? value : period
})
const shownMonth = useHeldWhileClosed(monthOpen, askedMonth)
/** «Оформить переезд аренды» of the month sheet: the rent dialog opens over it. */
const rentMoveItem = ref<UtilityItem | null>(null)
const rentMoveOpen = ref(false)
function moveRent(rent: UtilityItem) {
  rentMoveItem.value = rent
  rentMoveOpen.value = true
}
/** «Сверка с формулой» of an item's sheet or of the month sheet: the audit opens over the month sheet, instead of the item's. */
const auditId = ref('')
const auditOpen = ref(false)
function audit(meter: UtilityItem, from: 'item' | 'month') {
  auditId.value = meter.id
  auditOpen.value = true
  if (from === 'item') itemOpen.value = false
}
const historyOpen = flag('history')
const itemOpen = flag('item')

const items = useQuery({ queryKey: ['utilities'], queryFn: () => call<UtilityItem[]>('list_utility_items') })
const auditItem = computed(() => items.data.value?.find((entry) => entry.id === auditId.value) ?? null)
const itemId = computed(() => (typeof route.query.item === 'string' ? route.query.item : ''))
/** Closing drops `?item=`: the sliding dialog keeps its item instead of turning into a new one. */
const shownItemId = useHeldWhileClosed(itemOpen, itemId)
const backdateOpen = flag('backdate')
const backdateId = useHeldWhileClosed(backdateOpen, computed(() => (typeof route.query.backdate === 'string' ? route.query.backdate : '')))
const backdateItem = computed(() => items.data.value?.find((entry) => entry.id === backdateId.value) ?? null)
/** `?kind=housing` (Q100b): a new item opened from a rented home starts as «Аренда». */
const newKind = computed(() => (route.query.kind === 'housing' ? 'housing' : null))
const item = computed(() => (shownItemId.value === 'new' ? null : (items.data.value?.find((entry) => entry.id === shownItemId.value) ?? null)))
/**
 * `?item=<id>` opens once the item is known (Q108): a sheet shown while the list loads was a blank new item, and
 * the item arriving then wrote over what had been typed. An id that is not in the fresh list opens as before.
 */
const itemSheetOpen = computed({
  get: () => itemOpen.value && (shownItemId.value === 'new' || item.value !== null || !items.isFetching.value),
  set: (open: boolean) => {
    itemOpen.value = open
  },
})
</script>

<template>
  <UtilityMonthDialog
    v-model:open="monthOpen"
    :property-id="props.propertyId"
    :period="period"
    :initial="shownMonth"
    :focus-reading="meterOpen"
    @rent-move="moveRent"
    @audit="(meter) => audit(meter, 'month')"
  />
  <FormulaAuditDialog v-model:open="auditOpen" :item="auditItem" />
  <RentMoveDialog v-model:open="rentMoveOpen" :item="rentMoveItem" />
  <UtilityHistoryDialog v-model:open="historyOpen" :property-id="props.propertyId" />
  <UtilityDialog v-model:open="itemSheetOpen" :item="item" :property-id="props.propertyId" :kind="newKind" @audit="(meter) => audit(meter, 'item')">
    <template #rent-extra="{ form }"><ContractFields :state="form" /></template>
  </UtilityDialog>
  <BackdateUtilityDialog v-model:open="backdateOpen" :item="backdateItem" />
</template>
