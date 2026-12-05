<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { CalendarClock, Receipt } from 'lucide-vue-next'

import { MonthPaidLine } from '@/features/utility-month'
import { Money } from '@/entities/currency'
import { formatDayMonth } from '@/shared/lib/format'
import { Button } from '@/shared/ui/button'
import { TEXT_LINK } from '@/shared/ui/interactive'
import { RowMenu, useCopyAmountAction, useOpenAction } from '@/shared/ui/row-menu'

import type { MonthItemRow } from '../lib/month-rows'
import { utilityHereLink } from '../lib/utility-link'
import { useUtilityDraft } from '../model/use-utility-draft'

/**
 * One item of the home for the picked month: its name (opens the item) and what became of it — «✓ оплачено …» with
 * the operation, «к оплате» with «Оплатить» or «нет показаний» with «Внести».
 * A right click (a long press on touch) keeps «Записать расход» and «За прошлые месяцы…».
 */
const props = defineProps<{ row: MonthItemRow; period: string; account: string; due: string | null }>()
const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const draft = useUtilityDraft()
const openAction = useOpenAction()
const copyAmount = useCopyAmountAction()

const item = computed(() => props.row.line.item)
const status = computed(() => props.row.status)
const here = (sheet: Record<string, string>) => utilityHereLink(sheet, route.query)
const itemLink = computed(() => here({ item: item.value.id }))
/** «Оплатить» for a sum to pay, «Внести» for a meter not read: one button, only its target and name differ. */
const action = computed(() => {
  if (status.value.kind === 'due')
    return { to: here({ bill: props.period }), label: t('utilityStatus.pay'), attrs: { 'data-utility-pay': '' } }
  if (status.value.kind === 'noReading')
    return { to: here({ meter: props.period }), label: t('utilityStatus.enter'), attrs: { 'data-utility-readings': '' } }
  return null
})
const sum = computed(() => {
  const { kind } = status.value
  const amount = kind === 'paid' || kind === 'due' ? status.value.amount : null
  return amount === null ? null : { amount, currency: item.value.currency }
})
const actions = () => [
  openAction(() => void router.push(itemLink.value)),
  ...(sum.value ? [copyAmount(sum.value.amount, { currency: sum.value.currency, decimals: 0 })] : []),
  { id: 'record', label: t('utilities.recordExpense'), icon: Receipt, run: () => draft.mutate(item.value.id) },
  { id: 'backdate', label: t('utilityBackdate.action'), icon: CalendarClock, run: () => void router.push(here({ backdate: item.value.id })) },
]
</script>

<template>
  <RowMenu :actions="actions" :sheet="{ title: item.name }">
    <li class="flex min-h-16 items-center gap-3 py-2" data-utility-row :data-state="status.kind">
      <div class="grid min-w-0 flex-1 gap-0.5">
        <RouterLink :to="itemLink" :class="[TEXT_LINK, 'truncate text-base font-medium']" data-utility-item>{{ item.name }}</RouterLink>
        <MonthPaidLine v-if="status.kind === 'paid'" :tx="status.tx" :account="props.account" :amount="status.amount" :currency="item.currency" />
        <p v-else class="min-h-5 text-sm tabular-nums text-muted-foreground" data-utility-status>
          <template v-if="status.kind === 'due'">
            <span class="text-warning">{{ t('utilityStatus.due') }}</span>
            <Money :amount="status.amount" :currency="item.currency" :decimals="0" />
            <template v-if="props.due"> · {{ t('utilityStatus.until', { date: formatDayMonth(`${props.due}T12:00`) }) }}</template>
          </template>
          <template v-else>
            {{ t('utilityStatus.noReading') }}
            <template v-if="status.estimate"> · ≈ <Money :amount="status.estimate" :currency="item.currency" :decimals="0" /></template>
          </template>
        </p>
      </div>
      <Button v-if="action" as-child variant="outline" size="sm" class="min-w-24 shrink-0">
        <RouterLink :to="action.to" v-bind="action.attrs">{{ action.label }}</RouterLink>
      </Button>
    </li>
  </RowMenu>
</template>
