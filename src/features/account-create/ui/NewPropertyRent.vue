<script setup lang="ts">
import { useI18n } from 'vue-i18n'

import { ContactPicker } from '@/features/contact-select/@x/account-create'
import { AmountInput } from '@/shared/ui/amount-input'
import { DayOfMonthPicker } from '@/shared/ui/day-of-month-picker'
import { FormField } from '@/shared/ui/form-field'

import type { PropertyRentDraft, RentField } from '../lib/property-rent'

/**
 * The rent of a new rented home (owner 05.12: «аренду указываем один раз»): the company paid — the home's own contact —
 * the rent a month and its day (both required) and the deposit. Saving creates the home and its rent item together.
 */
const props = defineProps<{ currency: string; error: (field: RentField) => string | undefined }>()
const rent = defineModel<PropertyRentDraft>({ required: true })
const { t } = useI18n()
const suffix = () => props.currency.toUpperCase()
</script>

<template>
  <div class="grid gap-3" data-new-property-rent>
    <FormField for="new-property-company" :label="t('propertyRent.company')" :info="t('propertyRent.companyInfo')">
      <ContactPicker id="new-property-company" v-model="rent.contactId" />
    </FormField>
    <FormField for="new-property-rent" :label="t('propertyRent.amount')" required :error="props.error('rentAmount')">
      <AmountInput
        id="new-property-rent"
        v-model="rent.amount"
        placeholder="0"
        :calculator="false"
        :aria-invalid="props.error('rentAmount') ? true : undefined"
        data-new-property-rent-amount
      >
        <template #suffix>{{ suffix() }}</template>
      </AmountInput>
    </FormField>
    <div class="grid grid-cols-2 gap-3">
      <FormField for="new-property-rent-day" :label="t('propertyRent.dueDay')" required :error="props.error('rentDueDay')">
        <DayOfMonthPicker id="new-property-rent-day" v-model="rent.dueDay" :title="t('propertyRent.dueDay')" :invalid="Boolean(props.error('rentDueDay'))" />
      </FormField>
      <FormField for="new-property-deposit" :label="t('propertyRent.deposit')" :error="props.error('rentDeposit')">
        <AmountInput id="new-property-deposit" v-model="rent.deposit" placeholder="0" :calculator="false">
          <template #suffix>{{ suffix() }}</template>
        </AmountInput>
      </FormField>
    </div>
  </div>
</template>
