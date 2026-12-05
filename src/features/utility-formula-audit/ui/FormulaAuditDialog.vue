<script setup lang="ts">
import { computed, toRef } from 'vue'
import { useI18n } from 'vue-i18n'

import { Dialog } from '@/shared/ui/dialog'

import { useFormulaAudit } from '../model/use-formula-audit'
import type { FormulaAuditDialogProps } from '../utility-formula-audit.types'
import AuditMonths from './AuditMonths.vue'
import FitCard from './FitCard.vue'

/**
 * «Сверка с формулой»: what each paid month would have cost by the meter's formula against what was paid, and the
 * formulas that would have made the money add up — one tap writes the formula from the next unpaid month.
 */
const props = defineProps<FormulaAuditDialogProps>()
const open = defineModel<boolean>('open', { required: true })
const { t } = useI18n()
const { audit, current, apply } = useFormulaAudit(toRef(props, 'item'), open)
const unit = computed(() => (props.item && 'metered' in props.item.kind ? props.item.kind.metered.unit : ''))
const currency = computed(() => props.item?.currency ?? '')
const months = computed(() => audit.data.value?.months ?? [])
const fits = computed(() => audit.data.value?.fits ?? [])
const loaded = computed(() => audit.data.value !== undefined)
</script>

<template>
  <Dialog v-model:open="open" plain size="xl" overlay="utility-formula-audit" :title="t('formulaAudit.title', { name: props.item?.name ?? '' })">
    <div class="grid gap-5" data-formula-audit>
      <p class="font-mono text-sm text-muted-foreground" data-audit-current>{{ t('formulaAudit.current') }}: {{ current }}</p>
      <p v-if="loaded && !months.length" class="py-6 text-center text-sm text-muted-foreground" data-audit-empty>{{ t('formulaAudit.empty') }}</p>
      <template v-else-if="loaded">
        <section class="grid gap-2">
          <h3 class="heading-section text-base">{{ t('formulaAudit.months') }}</h3>
          <AuditMonths :months="months" :currency="currency" :unit="unit" />
        </section>
        <section class="grid gap-2">
          <h3 class="heading-section text-base">{{ t('formulaAudit.fits') }}</h3>
          <p v-if="audit.data.value?.note_few_months" class="text-sm text-muted-foreground" data-audit-few>{{ t('formulaAudit.fewMonths') }}</p>
          <ul class="grid gap-2">
            <FitCard
              v-for="fit in fits"
              :key="fit.kind"
              :fit="fit"
              :currency="currency"
              :pending="apply.isPending.value && apply.variables.value?.kind === fit.kind"
              @apply="apply.mutate(fit)"
            />
          </ul>
        </section>
      </template>
    </div>
  </Dialog>
</template>
