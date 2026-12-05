<script setup lang="ts">
import { keepPreviousData, useQuery } from '@tanstack/vue-query'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'

import { RentMoveDialog } from '@/features/rent-move'
import { ContractPages, RentCompanyCallout, contractStatus, useUtilityDraft } from '@/widgets/utility-list'
import { Money } from '@/entities/currency'
import { call } from '@/shared/api/ipc'
import { formatDate } from '@/shared/lib/format'
import { Button } from '@/shared/ui/button'

import SettingsCard from '../settings/SettingsCard.vue'
import RentMoves from './RentMoves.vue'

/**
 * «Аренда» of a rented home (mockup 1): the rent and its day, the deposit, «Договор до …» (warm inside the reminder window,
 * red once over), the contract's pages — a tap opens them in full screen — and the company paid: a callout that makes one
 * in a tap while none is linked. Drawn only when the home has a rent item; «Изменить» opens its sheet (the contract); «Переезд» sits next to it,
 * «Оплатить аренду» opens the rent's payment on its own (the month's bill leaves rent out).
 */
const props = defineProps<{ store: Store }>()
const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const utilities = useQuery({ queryKey: ['utilities'], queryFn: () => call<UtilityItem[]>('list_utility_items'), placeholderData: keepPreviousData })
const item = computed(() => utilities.data.value?.find((row) => row.active && row.property_id === props.store.id && 'housing' in row.kind) ?? null)
const terms = computed(() => (item.value && 'housing' in item.value.kind ? item.value.kind.housing : null))
const today = new Date().toISOString().slice(0, 10)
const status = computed(() => (terms.value ? contractStatus(terms.value.contract_to, terms.value.remind_days, today) : null))
const TONE = { ok: 'text-foreground', soon: 'text-warning', expired: 'text-destructive' } as const
const edit = () => item.value && void router.replace({ query: { ...route.query, item: item.value.id } })
const moving = ref(false)
const draft = useUtilityDraft()
const day = (value: string) => formatDate(`${value}T12:00`)
</script>

<template>
  <SettingsCard v-if="item && terms" :title="t('rentContract.cardTitle')" data-rent-card data-tour="rent-contract">
    <div class="grid gap-1 py-3 text-sm">
      <div class="flex items-center justify-between gap-2">
        <span>
          <Money :amount="terms.amount" :currency="item.currency" :decimals="0" /> / {{ t('rentContract.perMonth') }} ·
          {{ t('utilityTab.day', { day: terms.due_day }) }}
        </span>
        <span class="flex shrink-0 items-center">
          <Button type="button" variant="ghost" size="sm" data-rent-move data-tour="rent-move" @click="moving = true">{{ t('rentMove.short') }}</Button>
          <Button type="button" variant="ghost" size="sm" data-rent-edit @click="edit">{{ t('rentContract.edit') }}</Button>
        </span>
      </div>
      <RentMoves :item="item" :items="utilities.data.value ?? []" />
      <span v-if="terms.deposit" class="text-muted-foreground">
        {{ t('rentContract.deposit') }} <Money :amount="terms.deposit" :currency="item.currency" :decimals="0" />
      </span>
      <span v-if="terms.contract_to && status" :class="TONE[status]" data-contract-until :data-contract-status="status">
        {{ status === 'expired' ? t('rentContract.expired') : t('rentContract.until') }} <b>{{ day(terms.contract_to) }}</b>
        <span class="text-muted-foreground"> · {{ t('rentContract.remindIn', { count: terms.remind_days }) }}</span>
      </span>
      <Button v-else type="button" variant="ghost" class="h-9 w-fit px-0 text-muted-foreground underline underline-offset-4" data-contract-set @click="edit">
        {{ t('rentContract.setTerm') }}
      </Button>
    </div>
    <div class="py-3"><ContractPages :item-id="item.id" :title="t('rentContract.viewerTitle')" /></div>
    <div class="py-3"><RentCompanyCallout :item="item" :store="props.store" /></div>
    <div class="py-3">
      <Button type="button" class="h-11 w-full" :loading="draft.isPending.value" data-rent-pay data-tour="rent-pay" @click="draft.mutate(item.id)">
        {{ t('rentContract.pay') }}
      </Button>
    </div>
    <RentMoveDialog v-model:open="moving" :item="item" />
  </SettingsCard>
</template>
