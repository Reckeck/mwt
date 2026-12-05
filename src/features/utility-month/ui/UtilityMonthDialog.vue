<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

import { formatMonthKey } from '@/shared/lib/format'
import { Dialog } from '@/shared/ui/dialog'

import { useUtilityMonth } from '../model/use-utility-month'
import type { UtilityMonthDialogProps } from '../utility-month.types'
import MonthChips from './MonthChips.vue'
import MonthFooter from './MonthFooter.vue'
import MonthMoveBlock from './MonthMoveBlock.vue'
import MonthRow from './MonthRow.vue'

/**
 * «Ноябрь · ЖКХ и аренда» (mockup U3): one sheet for the home's month instead of «Показания» and «Счёт за …» — the
 * chips switch the month, a row per item (readings, the live calculation, the amount actually paid, the tick),
 * and the foot with the date, the wallet and «Только показания» / «Оплатить».
 */
const props = defineProps<UtilityMonthDialogProps>()
const open = defineModel<boolean>('open', { required: true })
/** «Оформить переезд аренды»: the sheet that owns the rent-move dialog opens it for the home's rent. */
const emit = defineEmits<{ rentMove: [item: UtilityItem]; audit: [item: UtilityItem] }>()
const { t } = useI18n()
const month = useUtilityMonth(props, open)
const { state, form } = month

const title = computed(() => {
  const name = formatMonthKey(month.period.value, { month: 'long' })
  return t('utilityMonth.title', { month: `${name.charAt(0).toUpperCase()}${name.slice(1)}` })
})
const empty = computed(() => Boolean(month.bill.value) && !month.bill.value?.lines.length)
const accountOf = (row: { paidTx: Transaction | null }) =>
  row.paidTx && 'payment' in row.paidTx ? month.storeName(row.paidTx.payment.store_id) : ''
</script>

<template>
  <Dialog v-model:open="open" plain size="sheet" overlay="utility-month" :title="title">
    <form id="utility-month-form" class="grid gap-1" data-utility-month @submit.prevent="month.submit('pay', $event)">
      <MonthChips v-model="month.period.value" :statuses="month.statuses.value" />
      <MonthMoveBlock
        v-if="month.movableMeters.value"
        v-model:on="month.move.on.value"
        v-model:day="month.move.day.value"
        :error="form.error('moveDay')"
        :offer-rent-move="!month.move.moved.value && Boolean(month.move.rent.value)"
        @rent-move="month.move.rent.value && emit('rentMove', month.move.rent.value)"
      />
      <p v-if="empty" class="py-3 text-sm text-muted-foreground">{{ t('utilities.empty') }}</p>
      <ul class="flex min-h-24 flex-col" :data-invalid="form.error('lines') ? '' : undefined">
        <MonthRow
          v-for="(row, index) in state.rows.value"
          :key="row.line.item.id"
          :row="row"
          :values="state.values.value"
          :period="month.period.value"
          :move="month.move.move.value"
          :account="accountOf(row)"
          :errors="form.errors.value"
          :focus-reading="props.focusReading && index === state.rows.value.findIndex((entry) => entry.fields.length)"
          @reading="state.setReading"
          @out="month.move.setOut"
          @into="month.move.setInto"
          @amount="(value) => state.setAmount(row.line.item.id, value)"
          @tick="(value) => state.setTick(row.line.item.id, value)"
          @audit="emit('audit', row.line.item)"
        />
      </ul>
      <p v-if="form.error('lines')" class="text-xs text-destructive" role="alert">{{ form.error('lines') }}</p>
      <MonthFooter
        v-model:date="month.date.value"
        v-model:store-id="month.storeId.value"
        :currency="month.currency.value"
        :total="month.total.value"
        :count="state.chosen.value.length"
        :wallets="month.wallets.value"
        :store-error="form.error('store')"
        :paying="month.pay.isPending.value"
        :saving="month.saveOnly.isPending.value"
        :readings-disabled="month.move.on.value"
        @readings="month.submit('readings', $event)"
      />
    </form>
  </Dialog>
</template>
