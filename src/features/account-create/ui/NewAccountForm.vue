<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { MoneyInput } from '@/entities/currency'
import { fiatRef } from '@/shared/lib/asset-ref'
import { localDay } from '@/shared/lib/datetime'
import { required, useFormValidation } from '@/shared/lib/form'
import { useSettingsStore } from '@/shared/store/settings'
import { Button } from '@/shared/ui/button'
import { DateTimePicker } from '@/shared/ui/date-time-picker'
import { FormField } from '@/shared/ui/form-field'
import { InfoRow } from '@/shared/ui/info-row'
import { Input } from '@/shared/ui/input'
import { OptionPicker } from '@/shared/ui/option-picker'
import { SwitchRow } from '@/shared/ui/switch-row'

import type { NewAccountRequest } from '../model/use-account-create'
import { createStoreInput, type NewAccountDraft, type NewAccountKindInfo, openingDayError } from '../lib/account-kinds'
import { useNewProperty } from '../model/use-new-property'
import NewPropertyFields from './NewPropertyFields.vue'
import NewPropertyPurchase from './NewPropertyPurchase.vue'

/**
 * «Новый счёт — details» (boards 388875, 1024607): the name, how much is there now (0 is fine — a reconcile fixes it
 * later), the currency, the group and whether it counts in «Можно потратить» — the same thing as the everyday group,
 * so the switch moves the account between «Повседневные» and «Накопления». Property and loans start without a sum.
 * «На дату» (Q97) under a sum: the day it was there, so the history starts then; today by default, never ahead.
 */
const props = defineProps<{ info: NewAccountKindInfo; pending: boolean }>()
const emit = defineEmits<{ submit: [request: NewAccountRequest] }>()
const { t } = useI18n()
const settings = useSettingsStore()

const today = localDay()
const fresh = (info: NewAccountKindInfo): NewAccountDraft => ({ name: '', amount: '', currency: settings.baseCurrency, purpose: info.purpose, at: today })
const draft = ref<NewAccountDraft>(fresh(props.info))
watch(
  () => props.info,
  (info) => (draft.value = fresh(info)),
)
const withSum = computed(() => props.info.opening && draft.value.amount.trim() !== '' && Number(draft.value.amount) !== 0)
const PURPOSES: Purpose[] = ['everyday', 'savings', 'investment', 'transit']
const purposeOptions = computed(() => PURPOSES.map((value) => ({ value, label: t(`purpose.${value}`), hint: t(`purpose.${value}Hint`) })))
const purpose = computed({
  get: () => draft.value.purpose ?? '',
  set: (value: string) => (draft.value.purpose = value as Purpose),
})
const everyday = computed({
  get: () => draft.value.purpose === 'everyday',
  set: (on) => (draft.value.purpose = on ? 'everyday' : 'savings'),
})

/** Property asks what it is and the facts of its kind (Q75); only the name is required. */
const property = useNewProperty(() => props.info)
const atError = computed(() => {
  const key = withSum.value ? openingDayError(draft.value.at, today) : null
  return key ? t(key) : null
})
const form = useFormValidation(() => ({ name: required(draft.value.name.trim(), 'required'), at: atError.value, ...property.errors() }))
function submit(event: Event) {
  const input = createStoreInput(props.info, draft.value, fiatRef(draft.value.currency), today)
  form.submit(() => emit('submit', { input: property.withProperty(input), rent: property.rentToCreate() }), event)
}
const ROW = 'flex min-h-13 w-full items-center justify-between gap-3 text-body'
const LINE = 'border-b border-border'
</script>

<template>
  <form id="new-account-form" class="grid gap-3" data-new-account-form @submit.prevent="submit">
    <FormField for="new-account-name" :label="t('newAccount.name')" required :error="form.error('name')">
      <Input id="new-account-name" v-model="draft.name" autocomplete="off" :aria-invalid="Boolean(form.error('name')) || undefined" />
    </FormField>
    <NewPropertyFields v-if="property.on.value" v-model="property.draft.value" v-model:rent="property.rent.value" :error="form.error" />
    <NewPropertyPurchase v-if="property.priced.value" v-model="property.purchase.value" v-model:currency="property.draft.value.currency" :error="form.error('purchaseFrom')" />
    <FormField v-if="props.info.opening" for="new-account-amount" :hint="t('newAccount.amountHint')">
      <!-- The opening sum and the account's currency are one field (Q105); the currency stays even with no sum. -->
      <MoneyInput
        id="new-account-amount"
        v-model:amount="draft.amount"
        v-model:currency="draft.currency"
        size="box"
        placeholder="0"
        :calculator="false"
        :kinds="['fiat']"
        :aria-label="t('newAccount.amount')"
      />
    </FormField>
    <div class="grid">
      <template v-if="withSum">
        <InfoRow :label="t('newAccount.at')" :info="t('newAccount.atInfo')" for="new-account-at" data-new-account-at>
          <DateTimePicker id="new-account-at" v-model="draft.at" row-label="" :max="today" :invalid="Boolean(form.error('at'))" />
        </InfoRow>
        <p v-if="form.error('at')" class="pt-1 text-xs text-destructive" role="alert">{{ form.error('at') }}</p>
      </template>
      <OptionPicker
        v-if="props.info.purpose"
        v-model="purpose"
        variant="row"
        :class="[ROW, LINE]"
        :label="t('newAccount.group')"
        :title="t('newAccount.group')"
        :options="purposeOptions"
      />
      <SwitchRow
        v-if="props.info.purpose"
        id="new-account-left-today"
        v-model="everyday"
        plain
        :class="ROW"
        label-class="text-body font-medium"
        :label="t('newAccount.leftToday')"
        data-new-account-left-today
      />
    </div>
    <Button type="submit" class="h-11 w-full text-base" :loading="props.pending" data-new-account-save>{{ t('newAccount.create') }}</Button>
  </form>
</template>
