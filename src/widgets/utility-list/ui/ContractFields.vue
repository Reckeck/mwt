<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

import { ItemRow, REMIND_DAYS_CHOICES, type UtilityForm } from '@/features/utility-edit'
import { DateTimePicker } from '@/shared/ui/date-time-picker'
import { OptionPicker } from '@/shared/ui/option-picker'

import ContractPages from './ContractPages.vue'

/**
 * The contract of a rent (mockup 3): the term, how many days before its end to remind and the pages of the contract.
 * The company paid is the home's, picked on its rent card. The pages need a saved item to attach to.
 */
const { t } = useI18n()
const props = defineProps<{ state: UtilityForm }>()
const { contractFrom, contractTo, remindDays, item, form } = props.state
const remindOptions = computed(() => REMIND_DAYS_CHOICES.map((days) => ({ value: String(days), label: t('rentContract.daysBefore', { count: days }) })))
</script>

<template>
  <ItemRow for="utility-contract-from" :label="t('rentContract.from')">
    <DateTimePicker id="utility-contract-from" v-model="contractFrom" mode="date" :placeholder="t('rentContract.notSet')" class="w-44" />
  </ItemRow>
  <ItemRow for="utility-contract-to" :label="t('rentContract.to')" :error="form.error('contractTo')">
    <DateTimePicker id="utility-contract-to" v-model="contractTo" mode="date" :placeholder="t('rentContract.notSet')" :invalid="Boolean(form.error('contractTo'))" class="w-44" />
  </ItemRow>
  <ItemRow for="utility-remind" :label="t('rentContract.remind')" :info="t('rentContract.remindInfo')">
    <OptionPicker id="utility-remind" v-model="remindDays" :title="t('rentContract.remind')" :options="remindOptions" class="h-9 w-48" />
  </ItemRow>
  <div class="grid gap-1 pt-3">
    <span class="text-body text-muted-foreground">{{ t('rentContract.pages') }}</span>
    <ContractPages :item-id="item?.id" :title="t('rentContract.viewerTitle')" />
  </div>
</template>
