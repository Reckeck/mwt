<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowRight } from 'lucide-vue-next'

import { formatQuantity } from '@/shared/lib/format'
import { AmountInput } from '@/shared/ui/amount-input'

import type { MeterField } from '../lib/meter-fields'
import type { MoveTyped } from '../lib/month-move'

/**
 * One meter around a move (mockup U3): «было → при выезде» of the old room, then «при въезде → сейчас» of the new one.
 * A meter whose month was paid with a move already (`field.split`) shows the same four readings as read, not editable.
 */
const props = defineProps<{
  field: MeterField
  values: Record<string, string>
  move: MoveTyped | null
  error?: string | null
}>()
const emit = defineEmits<{ out: [value: string]; into: [value: string]; now: [value: string] }>()
const { t } = useI18n()

/** A shown reading: `set` makes it a field, without it it is already read. */
interface Cell {
  key: string
  label: string
  text: string
  set?: (value: string) => void
}
const quantity = (value: string | null) => (value === null ? '—' : formatQuantity(value, 3))
const cells = computed<Cell[][]>(() => {
  const { field, move } = props
  const split = field.split
  const edit = !split && move !== null
  return [
    [
      { key: 'was', label: t('utilityMonth.was'), text: split ? split.was : (field.previous ?? '') },
      {
        key: 'out',
        label: t('utilityMonth.moveOut'),
        text: split ? split.out_reading : (move?.out[field.key] ?? ''),
        set: edit ? (value) => emit('out', value) : undefined,
      },
    ],
    [
      {
        key: 'in',
        label: t('utilityMonth.moveIn'),
        text: split ? split.in_reading : (move?.into[field.key] ?? ''),
        set: edit ? (value) => emit('into', value) : undefined,
      },
      {
        key: 'now',
        label: t('utilityMonth.now'),
        text: split ? (field.stored ?? '') : (props.values[field.key] ?? ''),
        set: edit ? (value) => emit('now', value) : undefined,
      },
    ],
  ]
})
const name = computed(() => props.field.item.name)
</script>

<template>
  <div class="grid grid-cols-[1fr_auto_1fr] items-center gap-x-1.5 gap-y-1" data-month-move-readings :data-split="props.field.split ? '' : undefined">
    <template v-for="(pair, index) in cells" :key="index">
      <small class="text-2xs text-muted-foreground" aria-hidden="true">{{ pair[0].label }}</small>
      <span aria-hidden="true" />
      <small class="text-2xs text-muted-foreground" aria-hidden="true">{{ pair[1].label }}</small>
      <template v-for="(cell, side) in pair" :key="cell.key">
        <ArrowRight v-if="side === 1" class="size-4 text-muted-foreground" aria-hidden="true" />
        <AmountInput
          v-if="cell.set"
          :id="`month-move-${cell.key}-${props.field.key}`"
          :model-value="cell.text"
          :calculator="false"
          :aria-label="`${name}, ${cell.label}`"
          :aria-invalid="props.error ? true : undefined"
          class="h-11 min-w-0 [&_input]:text-base"
          :data-move-reading="cell.key"
          :data-reading-input="cell.key === 'now' ? '' : undefined"
          @update:model-value="cell.set?.(String($event))"
        />
        <span v-else class="flex h-11 min-w-0 items-center rounded-lg border border-border px-3 tabular-nums" :data-move-reading="cell.key">
          {{ quantity(cell.text || null) }}
        </span>
      </template>
    </template>
    <p v-if="props.error" class="col-span-3 text-xs text-destructive" role="alert" data-invalid>{{ props.error }}</p>
  </div>
</template>
