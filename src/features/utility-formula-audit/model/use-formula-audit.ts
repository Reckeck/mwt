import { type Ref, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { call } from '@/shared/api/ipc'
import { PLANNING_KEYS } from '@/shared/lib/planning'
import { defaultRatesFrom } from '@/shared/lib/utility-period'
import { utilityInputOf } from '@/shared/lib/utility-input'

import { fitDraft } from '../lib/fit-draft'

/** The paid months of a meter against its formula, the formulas that would have made them add up, and «Применить». */
export function useFormulaAudit(item: Ref<UtilityItem | null>, open: Ref<boolean>) {
  const { t } = useI18n()
  const queryClient = useQueryClient()
  const id = computed(() => item.value?.id ?? '')
  const enabled = computed(() => open.value && Boolean(item.value))
  const audit = useQuery({
    queryKey: computed(() => ['utility-formula-audit', id.value]),
    queryFn: () => call<FormulaAudit>('utility_formula_audit', { itemId: id.value }),
    enabled,
    placeholderData: keepPreviousData,
  })
  const trend = useQuery({
    queryKey: computed(() => ['utility-trend', id.value]),
    queryFn: () => call<UtilityTrend>('get_meter_trend', { itemId: id.value }),
    enabled,
    placeholderData: keepPreviousData,
  })
  const meter = computed(() => (item.value && 'metered' in item.value.kind ? item.value.kind.metered : null))
  /** What the item is counted by now: its formula, else «тариф × расход». */
  const current = computed(
    () => meter.value?.formula?.trim() || `${meter.value?.tariff ?? ''} × ${meter.value?.unit ?? ''}`,
  )

  const apply = useMutation({
    mutationFn: (fit: FormulaFit) => {
      const stored = item.value
      const draft = stored && fitDraft(stored, fit.formula)
      if (!stored || !draft) throw new Error('not a meter')
      return call<UtilityItem>('update_utility_item', {
        input: {
          id: stored.id,
          item: draft,
          base: utilityInputOf(stored),
          rates_from: defaultRatesFrom(trend.data.value?.months ?? [], new Date()),
        },
      })
    },
    onSuccess: () => {
      for (const queryKey of [
        ['utilities'],
        ['utility-trend'],
        ['utility-bill'],
        ['utility-formula-audit'],
        ...PLANNING_KEYS,
      ])
        void queryClient.invalidateQueries({ queryKey })
    },
    meta: { error: 'formulaAudit.applyFailed', success: () => t('formulaAudit.applied') },
  })

  return { audit, current, apply }
}
