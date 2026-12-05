<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

import { getPropertyIcon } from '@/shared/lib/store-icons'
import { AmountInput } from '@/shared/ui/amount-input'
import { DateTimePicker } from '@/shared/ui/date-time-picker'
import { DayOfMonthPicker } from '@/shared/ui/day-of-month-picker'
import { FormField } from '@/shared/ui/form-field'
import { Input } from '@/shared/ui/input'
import { Label } from '@/shared/ui/label'
import { SwitchRow } from '@/shared/ui/switch-row'
import { ToggleGroup, ToggleGroupItem } from '@/shared/ui/toggle-group'

import { PROPERTY_KINDS, type PropertyDraft, type PropertyKind, propertyFieldsOf, propertyKindOf } from '../../lib/property-draft'
import type { PropertyFieldsProps } from './property-fields.types'
import PropertyCarFields from './PropertyCarFields.vue'

/**
 * What a property is (owner Q75, 29.11): the kind first — «Жильё», «Машина», «Участок», «Другое» — then the fields
 * that fit it; all of them may stay blank («Можно заполнить позже»). A home: the address, area, purchase and the
 * utilities pay day; a car: make and model, plate, mileage, papers and service; land and the rest: the address and
 * the purchase. The purchase currency is the consumer's `CurrencyPicker` in the `currency` slot (an entity does not
 * import another entity). A purchase recorded as an operation (Q94) is edited there: `purchaseRecorded` puts the
 * consumer's `purchase` slot (a link to the operation) in place of the price and date. A home may be «Аренда» (Q100):
 * then it has no purchase, and the consumer's `rent` slot asks for its company and rent; «Другое» has no address
 * (`propertyFieldsOf`).
 */
const props = withDefaults(defineProps<PropertyFieldsProps>(), {
  idPrefix: 'property',
  kindLocked: false,
  purchaseRecorded: false,
  rentLocked: false,
})
const draft = defineModel<PropertyDraft>({ required: true })
const { t } = useI18n()

const kind = computed(() => propertyKindOf(draft.value.category))
const fields = computed(() => propertyFieldsOf(kind.value, draft.value.rented))
function pick(value: unknown) {
  // A legacy house stays one while it is still a home.
  if (typeof value !== 'string' || value === kind.value) return
  draft.value.category = value as PropertyKind
}
// The draft keeps the day as text; the field picks it from the days 1–31 (owner 04.12: «можно сделать календарём»).
const payDay = computed({
  get: () => (draft.value.payDay ? Number(draft.value.payDay) : null),
  set: (day: number | null) => {
    draft.value.payDay = day === null ? '' : String(day)
  },
})
const id = (name: string) => `${props.idPrefix}-${name}`
const areaLabel = computed(() => (kind.value === 'land' ? t('property.areaSotki') : t('property.area')))
</script>

<template>
  <div class="grid gap-3" data-property-fields>
    <div v-if="!props.kindLocked" class="grid gap-1.5">
      <Label :for="id('kind')">{{ t('propertyCategory.title') }}</Label>
      <ToggleGroup
        :id="id('kind')"
        type="single"
        variant="outline"
        class="grid w-full grid-cols-4"
        :model-value="kind"
        @update:model-value="pick"
      >
        <ToggleGroupItem
          v-for="entry in PROPERTY_KINDS"
          :key="entry"
          :value="entry"
          class="h-16 min-w-0 flex-col gap-1 px-1 text-xs"
          :data-property-kind="entry"
        >
          <component :is="getPropertyIcon(entry)" class="size-5" />
          <span class="max-w-full truncate">{{ t(`propertyCategory.${entry}`) }}</span>
        </ToggleGroupItem>
      </ToggleGroup>
      <p class="text-xs text-muted-foreground">{{ t('propertyForm.later') }}</p>
    </div>
    <SwitchRow
      v-if="fields.rentable"
      :id="id('rented')"
      v-model="draft.rented"
      :label="t('propertyRent.toggle')"
      :info="t('propertyRent.info')"
      :hint="props.rentLocked ? t('propertyRent.locked') : undefined"
      :disabled="props.rentLocked"
      data-property-rented
    />
    <slot v-if="fields.rentable && draft.rented" name="rent" />
    <PropertyCarFields v-if="fields.car" v-model="draft" :id-prefix="props.idPrefix" :error="props.error" />
    <FormField v-if="fields.address" :for="id('address')" :label="t('property.address')">
      <Input :id="id('address')" v-model="draft.address" autocomplete="off" :placeholder="t('propertyForm.addressPlaceholder')" data-property-address />
    </FormField>
    <div v-if="fields.area" class="grid grid-cols-2 gap-3">
      <FormField :for="id('area')" :label="areaLabel" :error="props.error('area')">
        <Input :id="id('area')" v-model="draft.area" inputmode="decimal" autocomplete="off" />
      </FormField>
      <FormField v-if="fields.payDay" :for="id('pay-day')" :label="t('utilities.payDay')" :error="props.error('payDay')">
        <DayOfMonthPicker :id="id('pay-day')" v-model="payDay" :title="t('utilities.payDay')" :invalid="Boolean(props.error('payDay'))" />
      </FormField>
    </div>
    <slot v-if="fields.purchase && props.purchaseRecorded" name="purchase" />
    <div v-else-if="fields.purchase" class="grid grid-cols-2 gap-3">
      <FormField :for="id('purchased-at')" :label="t('propertyForm.purchasedAt')">
        <DateTimePicker :id="id('purchased-at')" v-model="draft.purchasedAt" />
      </FormField>
      <FormField :for="id('purchase-price')" :label="t('propertyForm.purchasePrice')" :error="props.error('purchasePrice')">
        <AmountInput :id="id('purchase-price')" v-model="draft.purchasePrice" placeholder="0" :calculator="false" />
      </FormField>
    </div>
    <slot name="currency" />
  </div>
</template>
