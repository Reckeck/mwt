<script setup lang="ts">
import { useI18n } from 'vue-i18n'

import { Money } from '@/entities/currency'
import { chartMonth } from '@/shared/lib/chart-theme'
import { formatMonthKey, formatPct, formatQuantity, signClass } from '@/shared/lib/format'
import { useIsPhone } from '@/shared/lib/phone'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/shared/ui/table'

/** «По месяцам»: a table on a desktop, two-line items on a phone. A paid amount above the formula is red, below it green. */
const props = defineProps<{ months: AuditMonth[]; currency: string; unit: string }>()
const { t } = useI18n()
const phone = useIsPhone()
const monthName = (period: string) => `${chartMonth(period)} ${formatMonthKey(period, { year: '2-digit' }).slice(-2)}`
</script>

<template>
  <ul v-if="phone" class="grid" data-audit-months>
    <li v-for="month in props.months" :key="month.period" class="grid gap-0.5 border-b border-border py-2.5" data-audit-month>
      <div class="flex items-baseline justify-between gap-3">
        <span class="text-body font-medium">{{ monthName(month.period) }}</span>
        <span class="text-sm tabular-nums" :class="signClass(month.diff)">
          <Money :amount="month.diff" :currency="props.currency" signed /> · {{ formatPct(month.diff_pct, { signed: true, decimals: 1 }) }}
        </span>
      </div>
      <div class="flex flex-wrap gap-x-3 text-sm text-muted-foreground tabular-nums">
        <span>{{ formatQuantity(month.consumption, 3) }} {{ props.unit }}</span>
        <span>{{ t('formulaAudit.byFormula') }} <Money :amount="month.formula_amount" :currency="props.currency" /></span>
        <span>{{ t('formulaAudit.paid') }} <Money :amount="month.paid" :currency="props.currency" /></span>
      </div>
    </li>
  </ul>
  <Table v-else data-audit-months>
    <TableHeader>
      <TableRow>
        <TableHead>{{ t('formulaAudit.month') }}</TableHead>
        <TableHead class="text-right">{{ t('formulaAudit.used') }}</TableHead>
        <TableHead class="text-right">{{ t('formulaAudit.byFormula') }}</TableHead>
        <TableHead class="text-right">{{ t('formulaAudit.paid') }}</TableHead>
        <TableHead class="text-right">{{ t('formulaAudit.diff') }}</TableHead>
      </TableRow>
    </TableHeader>
    <TableBody>
      <TableRow v-for="month in props.months" :key="month.period" data-audit-month>
        <TableCell>{{ monthName(month.period) }}</TableCell>
        <TableCell class="text-right tabular-nums">{{ formatQuantity(month.consumption, 3) }} {{ props.unit }}</TableCell>
        <TableCell class="text-right tabular-nums"><Money :amount="month.formula_amount" :currency="props.currency" /></TableCell>
        <TableCell class="text-right tabular-nums"><Money :amount="month.paid" :currency="props.currency" /></TableCell>
        <TableCell class="text-right tabular-nums" :class="signClass(month.diff)">
          <Money :amount="month.diff" :currency="props.currency" signed /> · {{ formatPct(month.diff_pct, { signed: true, decimals: 1 }) }}
        </TableCell>
      </TableRow>
    </TableBody>
  </Table>
</template>
