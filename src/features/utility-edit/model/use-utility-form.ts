import { type InjectionKey, type Ref, computed, inject, provide, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useQuery } from '@tanstack/vue-query'

import {
  firstError,
  integerInRange,
  nonNegativeAmount,
  positiveAmount,
  required,
  useEditBase,
  useFormValidation,
} from '@/shared/lib/form'
import { flattenStoreTree } from '@/shared/lib/store-tree'
import { call } from '@/shared/api/ipc'
import { useStoreTree } from '@/shared/api/queries'
import { useSettingsStore } from '@/shared/store/settings'

import { contractEndIssue } from '../lib/contract-term'
import { utilityInputOf } from '@/shared/lib/utility-input'
import { unitIssue } from '../lib/utility-fields'
import { type MeterMode, useFormulaPreview, zoneKey } from '../meter-formula'
import type { UtilityKindName, ZoneCount } from '../utility-edit.constants'
import type { UtilityDialogProps } from '../utility-edit.types'
import { useContractState } from './use-contract-state'
import { lastReadings } from './last-readings'

/**
 * Everything the item sheet holds (boards 482971, 1029880): the name, the kind,
 * the fields of the kind, whether it is on, and their checks. The sheet is one form; it fills itself as soon as it
 * is open — also when it mounts open (a page opened at `?item=new`, Q89: it used to stay blank and refuse silently).
 */
function setup(props: UtilityDialogProps, open: Ref<boolean>) {
  const { t, locale } = useI18n()
  const settings = useSettingsStore()
  const tree = useStoreTree()
  const nodes = computed(() => flattenStoreTree(tree.data.value ?? []).filter((node) => !node.store.archived))
  /** Bills belong to a property; only top-level property wallets qualify. */
  const properties = computed(() =>
    nodes.value.filter((node) => node.store.kind === 'property' && !node.store.parent_id),
  )

  const editing = computed(() => Boolean(props.item))
  const name = ref('')
  const kind = ref<UtilityKindName>('metered')
  const unit = ref('')
  const tariff = ref('')
  const meterMode = ref<MeterMode>('tariff')
  const formula = ref('')
  /** Zone names as stored: kept when an edited meter has its own. */
  const zoneNames = ref<string[]>([])
  const amount = ref('')
  const deposit = ref('')
  const dueDay = ref('')
  const automationId = ref('')
  const contract = useContractState()
  const currency = ref('')
  const storeId = ref('')
  const propertyId = ref('')
  const category = ref('utilities')
  /** Whether the item is on; «Сделать неактивной» turns it off and saves. */
  const active = ref(true)

  const zoneCount = computed<ZoneCount | null>(() =>
    zoneNames.value.length === 0
      ? 'one'
      : zoneNames.value.length === 2
        ? 'two'
        : zoneNames.value.length === 3
          ? 'three'
          : null,
  )
  function setZoneCount(count: ZoneCount) {
    if (count === zoneCount.value) return
    zoneNames.value = count === 'one' ? [] : t(`utilityEdit.zoneNames.${count}`).split(', ')
  }

  /** Writes an item (or the blank default) into the form; opening and `Refresh` both go through it. */
  function fill(item: UtilityInput | null) {
    name.value = item?.name ?? ''
    const current = item?.kind ?? null
    kind.value = !current
      ? (props.kind ?? 'metered')
      : 'metered' in current
        ? 'metered'
        : 'static' in current
          ? 'static'
          : 'housing'
    const meter = current && 'metered' in current ? current.metered : null
    unit.value = meter?.unit ?? ''
    tariff.value = meter?.tariff ?? ''
    formula.value = meter?.formula ?? ''
    meterMode.value = formula.value ? 'formula' : 'tariff'
    zoneNames.value = meter?.zones ?? []
    amount.value =
      current && 'static' in current
        ? current.static.amount
        : current && 'housing' in current
          ? current.housing.amount
          : ''
    const rent = current && 'housing' in current ? current.housing : null
    deposit.value = rent?.deposit ?? ''
    automationId.value = rent?.automation_id ?? ''
    contract.fill(rent)
    storeId.value = item?.store_id ?? ''
    propertyId.value = item?.property_id || props.propertyId || properties.value[0]?.store.id || ''
    // Q100b: a new rent starts on the home's pay day
    dueDay.value = rent ? String(rent.due_day) : !item && kind.value === 'housing' ? homePayDay() : ''
    category.value = item?.category ?? (kind.value === 'housing' ? 'rent_mortgage' : 'utilities')
    active.value = item?.active ?? true
    // Last: the default reads the property and the wallet just set.
    currency.value = item?.currency ?? propertyCurrency.value
  }
  const homePayDay = () => {
    const day = nodes.value.find((node) => node.store.id === propertyId.value)?.store.property?.utilities_pay_day
    return day ? String(day) : ''
  }
  /** A new item is in the paying wallet's money (Q89: Cash in ฿ bills in ฿), else the property's, its other items', the budget's. */
  const items = useQuery({
    queryKey: ['utilities'],
    queryFn: () => call<UtilityItem[]>('list_utility_items'),
    enabled: open,
  })
  const propertyCurrency = computed(() => {
    const store = nodes.value.find((node) => node.store.id === propertyId.value)?.store
    const wallet = nodes.value.find((node) => node.store.id === storeId.value)?.store
    return (
      wallet?.currency ||
      store?.currency ||
      store?.property?.currency ||
      items.data.value?.find((entry) => entry.property_id === propertyId.value)?.currency ||
      settings.vault?.budget_currency ||
      settings.baseCurrency
    )
  })
  // Also once the edited item arrives: a page opened at `?item=<id>` has the list still loading.
  watch(
    [open, () => props.item?.id],
    ([isOpen]) => {
      if (isOpen) fill(props.item ? utilityInputOf(props.item) : null)
    },
    { immediate: true },
  )
  watch([propertyCurrency, open], () => {
    if (open.value && !editing.value) currency.value = propertyCurrency.value
  })
  watch(kind, (next) => {
    if (editing.value) return
    category.value = next === 'housing' ? 'rent_mortgage' : 'utilities'
  })

  /** An edited meter checks its formula on its last real readings. */
  const trend = useQuery({
    // no placeholder: another item's readings must not check this one
    queryKey: computed(() => ['utility-trend', props.item?.id]),
    queryFn: () => call<UtilityTrend>('get_meter_trend', { itemId: props.item?.id }),
    enabled: computed(() => open.value && Boolean(props.item)),
  })
  const sample = computed(() => (props.item ? lastReadings(trend.data.value, zoneNames.value) : null))
  const preview = useFormulaPreview({ tariff, mode: meterMode, formula, zones: zoneNames, sample })

  const utilityKind = computed<UtilityKind>(() => {
    if (kind.value === 'metered') {
      const own = meterMode.value === 'formula' ? formula.value.trim() : ''
      return {
        metered: {
          unit: unit.value.trim(),
          tariff: tariff.value.trim() || '0',
          formula: own || null,
          zones: zoneNames.value,
        },
      }
    }
    if (kind.value === 'static') return { static: { amount: amount.value.trim() } }
    return {
      housing: {
        amount: amount.value.trim(),
        deposit: deposit.value.trim() || null,
        due_day: Number(dueDay.value),
        automation_id: automationId.value || null,
        ...contract.input(),
      },
    }
  })

  /** The item as the form would save it. */
  const currentInput = (): UtilityInput => ({
    name: name.value.trim(),
    active: active.value,
    kind: utilityKind.value,
    currency: currency.value,
    property_id: propertyId.value,
    store_id: storeId.value || null,
    category: category.value,
  })

  /** The item as the sync keeps it now (`['utilities']` is re-read after `vault-synced`); the prop may be a stale copy. */
  const edit = useEditBase({
    open,
    entity: () => props.item,
    live: () => (props.item ? items.data.value?.find((entry) => entry.id === props.item?.id) : undefined),
    model: utilityInputOf,
  })
  function refreshFromOtherDevice() {
    edit.refresh(currentInput, fill)
  }

  /** Up to 4 zones, each named once — what `check_utility` refuses. */
  const zonesError = computed(() => {
    const keys = zoneNames.value.map(zoneKey)
    return new Set(keys).size !== keys.length || keys.length > 4 ? t('utilities.zonesInvalid') : null
  })
  const formulaError = computed(() => {
    const issue = preview.value?.issue
    if (!issue || !formula.value.trim()) return null
    return t('utilities.formulaIssue', {
      position: issue.position,
      text: locale.value === 'ru' ? issue.text_ru : issue.text_en,
    })
  })
  const form = useFormValidation(
    () => {
      const first = { name: required(name.value), property: required(propertyId.value, 'pick') }
      const metered = kind.value === 'metered'
      const rent = kind.value === 'housing'
      return {
        ...first,
        unit: metered
          ? firstError(required(unit.value), unitIssue(unit.value) ? t('utilityEdit.unitIsNumber') : null)
          : null,
        tariff: metered && meterMode.value === 'tariff' ? positiveAmount(tariff.value) : null,
        zones: metered ? zonesError.value : null,
        formula:
          metered && meterMode.value === 'formula' ? firstError(required(formula.value), formulaError.value) : null,
        amount: metered ? null : positiveAmount(amount.value),
        deposit: rent ? nonNegativeAmount(deposit.value) : null,
        dueDay: rent ? firstError(required(dueDay.value), integerInRange(dueDay.value, 1, 31)) : null,
        contractTo: rent ? contractEndIssue(contract.contractFrom.value, contract.contractTo.value) : null,
      }
    },
    { resetOn: open },
  )

  const propertyName = computed(
    () => properties.value.find((node) => node.store.id === propertyId.value)?.store.name ?? '',
  )

  return {
    editing,
    item: computed(() => props.item ?? null),
    name,
    kind,
    unit,
    tariff,
    meterMode,
    formula,
    zoneNames,
    zoneCount,
    setZoneCount,
    amount,
    deposit,
    dueDay,
    automationId,
    ...contract.refs,
    currency,
    storeId,
    propertyId,
    category,
    active,
    trend,
    sample,
    preview,
    utilityKind,
    form,
    nodes,
    properties,
    propertyName,
    currentInput,
    editBase: edit.base,
    changedElsewhere: edit.changedElsewhere,
    refreshFromOtherDevice,
  }
}

export type UtilityForm = ReturnType<typeof setup>
const KEY: InjectionKey<UtilityForm> = Symbol('utility-form')

export function provideUtilityForm(props: UtilityDialogProps, open: Ref<boolean>) {
  const state = setup(props, open)
  provide(KEY, state)
  return state
}

export function useUtilityForm() {
  const state = inject(KEY)
  if (!state) throw new Error('useUtilityForm outside UtilityDialog')
  return state
}
