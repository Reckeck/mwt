<script setup lang="ts">
import { useI18n } from 'vue-i18n'

import { Button } from '@/shared/ui/button'
import { DayOfMonthPicker } from '@/shared/ui/day-of-month-picker'
import { Label } from '@/shared/ui/label'
import { SwitchRow } from '@/shared/ui/switch-row'

/**
 * «Переезд в этом месяце» (mockup U3): one bill for two rooms. On, the one-rate meters ask for the old room's last reading
 * and the new room's first one; the day is the first one in the new room. A month with no rent move offers to make it.
 */
const props = defineProps<{ error?: string | null; offerRentMove: boolean }>()
const on = defineModel<boolean>('on', { required: true })
const day = defineModel<number | null>('day', { required: true })
const emit = defineEmits<{ rentMove: [] }>()
const { t } = useI18n()
</script>

<template>
  <div class="grid gap-2 border-b border-border py-3" data-month-move>
    <SwitchRow id="month-move-on" v-model="on" plain :label="t('utilityMonth.move')" :info="t('utilityMonth.moveInfo')" data-month-move-on />
    <div v-if="on" class="grid gap-1" :data-invalid="props.error ? 'true' : undefined">
      <div class="flex items-center justify-between gap-3">
        <Label for="month-move-day" required>{{ t('utilityMonth.moveDay') }}</Label>
        <DayOfMonthPicker id="month-move-day" v-model="day" :title="t('utilityMonth.moveDay')" :invalid="Boolean(props.error)" />
      </div>
      <p v-if="props.error" class="text-xs text-destructive" role="alert">{{ props.error }}</p>
    </div>
    <Button v-if="props.offerRentMove" type="button" variant="outline" class="h-11 w-full" data-month-rent-move @click="emit('rentMove')">
      {{ t('utilityMonth.rentMove') }}
    </Button>
  </div>
</template>
