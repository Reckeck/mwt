<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { ChevronRight } from 'lucide-vue-next'

import { ContactPicker } from '@/features/contact-select'
import { useContacts } from '@/shared/api/queries'
import { openEntity } from '@/shared/lib/entity-link'
import { Button } from '@/shared/ui/button'

import { companyNameOf } from '../lib/contract-status'
import { companyOf, useRentCompany } from '../model/use-rent-company'
import RelinkPayments from './RelinkPayments.vue'

/**
 * The home's company on its rent card (mockups 1 and 5): the property's own contact, so every utility payment of the
 * home names it. Without one: a dashed callout — one tap creates a company
 * named after the home and links it, or one is picked from the contacts. With one: «Платим компании X ›» (its page lists
 * every payment) and, while some past payments name none, «Привязать прошлые платежи (N)».
 */
const props = defineProps<{ item: UtilityItem; store: Store }>()
const { t } = useI18n()
const company = useRentCompany(() => props.item, () => props.store)
const contacts = useContacts()
const contactId = computed(() => companyOf(props.store, props.item))
const contactName = computed(() => contacts.data.value?.find((entry) => entry.id === contactId.value)?.name ?? '')
const suggested = computed(() => companyNameOf(props.store.name))
const busy = computed(() => company.create.isPending.value || company.link.isPending.value)

async function createAndLink() {
  const created = await company.create.mutateAsync(suggested.value)
  company.link.mutate(created.id)
}
</script>

<template>
  <div v-if="contactId" class="grid gap-2" data-rent-company>
    <Button
      type="button"
      variant="outline"
      class="h-auto min-h-11 justify-between whitespace-normal rounded-xl border-dashed px-3 text-left text-sm font-normal"
      data-rent-company-open
      @click="openEntity({ kind: 'contact', id: contactId })"
    >
      <span>{{ t('rentContract.payingTo') }} <b>{{ contactName }}</b> — {{ t('rentContract.payingToTail') }}</span>
      <ChevronRight class="size-4 shrink-0 text-muted-foreground" />
    </Button>
    <RelinkPayments :count="company.unlinked.data.value ?? 0" :pending="company.relink.isPending.value" @relink="company.relink.mutate()" />
  </div>
  <div v-else class="grid gap-2 rounded-xl border border-dashed border-border p-3 text-sm" data-rent-company-offer>
    <p>{{ t('rentContract.offer') }}</p>
    <Button type="button" class="h-11" :loading="busy" data-rent-company-create @click="createAndLink">
      {{ t('rentContract.createNamed', { name: suggested }) }}
    </Button>
    <ContactPicker :model-value="''" required @update:model-value="(id) => id && company.link.mutate(id)">
      <template #trigger>
        <Button type="button" variant="outline" class="h-11 w-full" data-rent-company-pick>{{ t('rentContract.pickContact') }}</Button>
      </template>
    </ContactPicker>
  </div>
</template>
