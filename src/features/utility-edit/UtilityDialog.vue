<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { CalendarClock, Scale, Trash2 } from 'lucide-vue-next'

import { Money } from '@/entities/currency'
import { ComboStoreNodeSelect } from '@/entities/store'
import { useCategories } from '@/shared/api/queries'
import { categoryLabel } from '@/shared/lib/categories'
import { formatMonthKey } from '@/shared/lib/format'
import { AdvancedFields } from '@/shared/ui/advanced-fields'
import { Button } from '@/shared/ui/button'
import { Combobox } from '@/shared/ui/combobox'
import { ConfirmButton } from '@/shared/ui/confirm-button'
import { Dialog } from '@/shared/ui/dialog'
import { FormField } from '@/shared/ui/form-field'
import { Input } from '@/shared/ui/input'
import { SyncChangedBanner } from '@/shared/ui/sync-changed-banner'
import { ToggleGroup, ToggleGroupItem } from '@/shared/ui/toggle-group'

import { useDeleteUtility } from './model/use-delete-utility'
import { useRatesFrom } from './model/use-rates-from'
import { useSaveUtility } from './model/use-save-utility'
import { provideUtilityForm } from './model/use-utility-form'
import { ItemRow } from './ui/item-row'
import { MeterFields } from './ui/meter-fields'
import { RatesFromField, RatesHistory } from './ui/rates-from'
import { RentFields } from './ui/rent-fields'
import { UTILITY_KINDS, type UtilityKindName } from './utility-edit.constants'
import type { UtilityDialogProps } from './utility-edit.types'

/**
 * «Статья · Электричество» (boards 482971, 1029880): how the item is counted (by meter, fixed, rent), its rows, what
 * it cost on average and what next month will likely cost, «Сохранить» and «Сделать неактивной». A new item adds
 * its name on top; the wallet and the category sit under «Ещё».
 */
const props = withDefaults(defineProps<UtilityDialogProps>(), { item: null, propertyId: '' })
const open = defineModel<boolean>('open', { required: true })
/** «Сверка с формулой»: the sheet that owns the audit dialog opens it for this meter. */
const emit = defineEmits<{ audit: [item: UtilityItem] }>()
const { t } = useI18n()

const state = provideUtilityForm(props, open)
const { editing, name, kind, storeId, category, active, nodes, form, trend, currency, changedElsewhere, refreshFromOtherDevice } = state
const ratesFrom = useRatesFrom(() => props.item, () => state.utilityKind.value, () => trend.data.value?.months, open)
const remove = useDeleteUtility(() => (open.value = false))
const save = useSaveUtility(props, state, ratesFrom.ratesFrom, () => (open.value = false))

const categories = useCategories()
const categoryOptions = computed(() =>
  (categories.data.value ?? []).filter((entry) => entry.group === 'fixed').map((entry) => ({ value: entry.key, label: categoryLabel(entry, t) })),
)
const title = computed(() => t('utilitiesScreen.item.title', { name: editing.value ? (props.item?.name ?? '') : name.value.trim() || t('utilitiesScreen.item.new') }))
const nextMonth = computed(() => {
  const last = trend.data.value?.months.at(-1)?.period
  if (!last) return ''
  const [year, month] = last.split('-').map(Number)
  return formatMonthKey(`${month === 12 ? year + 1 : year}-${String((month % 12) + 1).padStart(2, '0')}`, { month: 'long' }).toLowerCase()
})
const route = useRoute()
const router = useRouter()
/** «За прошлые месяцы…» (Q93b): this sheet gives way to the item's past months. */
function openBackdate() {
  if (props.item) void router.replace({ query: { ...route.query, item: undefined, backdate: props.item.id } })
}
function onKind(value: unknown) {
  if (value) kind.value = value as UtilityKindName
}

function submit(event?: Event) {
  form.submit(() => save.mutate(), event)
}
/** «Сделать неактивной»: the item leaves the bill and the cards; saved at once. */
function toggleActive() {
  active.value = !active.value
  form.submit(() => save.mutate())
}
</script>

<template>
  <Dialog overlay="utility" v-model:open="open" plain size="sheet" :title="title">
    <form id="utility-form" class="grid [&>:nth-last-child(2)]:border-b-0" data-utility-item @submit.prevent="submit($event)">
      <SyncChangedBanner v-if="changedElsewhere" class="mb-3" @refresh="refreshFromOtherDevice" />
      <p v-if="form.error('property')" class="mb-2 text-xs text-destructive" role="alert" data-invalid>{{ form.error('property') }}</p>
      <ToggleGroup :model-value="kind" type="single" variant="segmented" :spacing="1" class="mb-1 grid w-full grid-cols-3" @update:model-value="onKind">
        <ToggleGroupItem v-for="entry in UTILITY_KINDS" :key="entry" :value="entry">{{ t(`utilitiesScreen.item.kind.${entry}`) }}</ToggleGroupItem>
      </ToggleGroup>
      <ItemRow v-if="!editing" for="utility-name" :label="t('utilities.name')" required :error="form.error('name')">
        <Input id="utility-name" v-model="name" class="h-9 w-48 text-right" :placeholder="t('utilities.namePlaceholder')" />
      </ItemRow>
      <MeterFields v-if="kind === 'metered'" />
      <RentFields v-else><template #extra><slot name="rent-extra" :form="state" /></template></RentFields>
      <RatesHistory v-if="editing && props.item" :item="props.item" />
      <RatesFromField v-if="editing && ratesFrom.changed.value" :state="ratesFrom" />
      <Button v-if="editing" type="button" variant="ghost" class="h-11 justify-self-start px-0 text-body" data-utility-backdate-open @click="openBackdate">
        <CalendarClock class="size-4" />{{ t('utilityBackdate.action') }}
      </Button>
      <Button
        v-if="editing && props.item && kind === 'metered'"
        type="button"
        variant="ghost"
        class="h-11 justify-self-start px-0 text-body"
        data-utility-audit-open
        data-tour="utility-formula-audit"
        @click="props.item && emit('audit', props.item)"
      >
        <Scale class="size-4" />{{ t('formulaAudit.action') }}
      </Button>
      <ItemRow v-if="editing && props.item" :label="t('utilities.delete')">
        <ConfirmButton
          :label="t('utilities.delete')"
          :confirm-label="t('actions.confirmDeleteNamed', { name: props.item.name })"
          :disabled="remove.isPending.value"
          data-utility-delete
          data-tour="utility-delete"
          @confirm="props.item && remove.mutate(props.item.id)"
        >
          <Trash2 class="size-4" />
        </ConfirmButton>
      </ItemRow>
      <template v-if="editing">
        <ItemRow :label="t('utilitiesScreen.item.average')">
          <Money v-if="trend.data.value?.average" :amount="trend.data.value.average" :currency="currency" :decimals="0" />
          <span v-else class="text-muted-foreground">—</span>
        </ItemRow>
        <ItemRow v-if="trend.data.value?.forecast" :label="t('utilitiesScreen.item.forecast', { month: nextMonth })">
          ≈ <Money :amount="trend.data.value.forecast" :currency="currency" :decimals="0" />
        </ItemRow>
      </template>
      <AdvancedFields class="pt-2">
        <div class="grid gap-3">
          <FormField for="utility-store" :label="t('utilityEdit.store')">
            <ComboStoreNodeSelect id="utility-store" v-model="storeId" :nodes="nodes" :empty-label="t('utilities.anyStore')" :placeholder="t('utilities.anyStore')" />
          </FormField>
          <FormField for="utility-category" :label="t('utilities.category')">
            <Combobox id="utility-category" v-model="category" :options="categoryOptions" :placeholder="t('utilities.category')" />
          </FormField>
        </div>
      </AdvancedFields>
    </form>
    <template #footer>
      <div class="grid w-full gap-2" :class="editing && 'grid-cols-2'">
        <Button type="submit" form="utility-form" class="h-11 text-base" :loading="save.isPending.value" data-wizard-save>{{ t('actions.save') }}</Button>
        <Button v-if="editing" type="button" variant="outline" class="h-11 text-base" :disabled="save.isPending.value" @click="toggleActive">
          {{ active ? t('utilitiesScreen.item.deactivate') : t('utilitiesScreen.item.activate') }}
        </Button>
      </div>
    </template>
  </Dialog>
</template>
