<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

import { Money, useConverted } from '@/entities/currency'
import { StoreNodeSelect } from '@/entities/store'
import { localDate } from '@/shared/lib/planning'
import { Button } from '@/shared/ui/button'
import { DateTimePicker } from '@/shared/ui/date-time-picker'
import { FormField } from '@/shared/ui/form-field'

/**
 * The foot of the month sheet (mockup U3): the pay date, what the ticked rows come to, the wallet it leaves (with
 * «спишется ≈ …» when the wallet keeps another currency) and the two ways out.
 */
const props = defineProps<{
  currency: string
  total: number
  count: number
  wallets: StoreTreeNode[]
  storeError?: string
  paying: boolean
  saving: boolean
  /** «Только показания» cannot hold a move: the readings around it are saved with the payment. */
  readingsDisabled?: boolean
}>()
const date = defineModel<string>('date', { required: true })
const storeId = defineModel<string>('storeId', { required: true })
const emit = defineEmits<{ pay: [event: Event]; readings: [event: Event] }>()
const { t } = useI18n()

const wallet = computed(() => props.wallets.find((node) => node.store.id === storeId.value))
const walletCurrency = computed(() => {
  const balances = wallet.value?.balances ?? []
  return balances.length === 1 ? balances[0].asset.symbol.toLowerCase() : ''
})
const differs = computed(() => Boolean(walletCurrency.value) && walletCurrency.value !== props.currency.toLowerCase() && props.total > 0)
const converted = useConverted(
  () => props.total,
  () => props.currency.toLowerCase(),
  () => walletCurrency.value,
  () => '',
  () => differs.value,
)
const today = localDate(new Date())
</script>

<template>
  <div class="grid gap-1">
    <DateTimePicker v-model="date" mode="date" required :max="today" :row-label="t('utilityBill.date')" data-month-date />
    <div class="flex min-h-12 items-baseline justify-between gap-2 pt-1">
      <span class="text-sm text-muted-foreground">{{ t('utilityMonth.toPay', { count: props.count }) }}</span>
      <b class="text-xl tabular-nums" data-month-total><Money :amount="props.total" :currency="props.currency" :decimals="0" /></b>
    </div>
    <FormField for="month-store" :error="props.storeError">
      <StoreNodeSelect id="month-store" v-model="storeId" variant="plate" :nodes="props.wallets" :invalid="Boolean(props.storeError)" :placeholder="t('utilityBill.pickStore')" />
    </FormField>
    <p class="min-h-4 text-xs text-muted-foreground" data-month-converted>
      <template v-if="differs && converted.data.value != null">
        {{ t('utilityMonth.charged') }} <Money :amount="converted.data.value" :currency="walletCurrency" :decimals="0" />
      </template>
    </p>
    <div class="grid grid-cols-[1fr_1.5fr] gap-2 pt-1">
      <Button
        type="button"
        variant="outline"
        class="h-11 text-base"
        :loading="props.saving"
        :disabled="props.readingsDisabled"
        data-month-readings
        @click="emit('readings', $event)"
      >
        {{ t('utilityMonth.readingsOnly') }}
      </Button>
      <Button type="submit" class="h-11 text-base" :loading="props.paying" data-month-pay>
        <span>{{ t('utilitiesScreen.bill.pay') }} <Money :amount="props.total" :currency="props.currency" :decimals="0" /></span>
      </Button>
    </div>
  </div>
</template>
