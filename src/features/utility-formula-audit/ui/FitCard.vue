<script setup lang="ts">
import { useI18n } from 'vue-i18n'

import { Money } from '@/entities/currency'
import { formatPct } from '@/shared/lib/format'
import { Badge } from '@/shared/ui/badge'
import { Button } from '@/shared/ui/button'

/** One candidate formula: its text, whether it adds up, its largest miss, «Применить». */
const props = defineProps<{ fit: FormulaFit; currency: string; pending: boolean }>()
const emit = defineEmits<{ apply: [] }>()
const { t } = useI18n()
</script>

<template>
  <li class="grid gap-1 rounded-lg border border-border p-3" data-audit-fit :data-fit-kind="props.fit.kind">
    <div class="flex flex-wrap items-center gap-2">
      <code class="font-mono text-body break-normal [overflow-wrap:normal]" data-audit-fit-formula>{{ props.fit.formula }}</code>
      <Badge v-if="props.fit.matches" variant="success">{{ t('formulaAudit.matches') }}</Badge>
    </div>
    <div class="flex items-center justify-between gap-3">
      <p class="min-w-0 text-sm whitespace-nowrap text-muted-foreground tabular-nums">
        {{ t('formulaAudit.maxMiss') }} <Money :amount="props.fit.max_miss" :currency="props.currency" /> ·
        {{ formatPct(props.fit.max_miss_pct, { decimals: 1 }) }}
      </p>
      <Button type="button" variant="outline" class="h-10 shrink-0" :loading="props.pending" data-audit-apply @click="emit('apply')">
        {{ t('formulaAudit.apply') }}
      </Button>
    </div>
  </li>
</template>
