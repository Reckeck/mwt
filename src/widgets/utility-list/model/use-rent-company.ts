import { useI18n } from 'vue-i18n'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import type { MaybeRefOrGetter } from 'vue'
import { computed, toValue } from 'vue'

import { storeUpdateInput } from '@/entities/store'
import { call } from '@/shared/api/ipc'
import { PLANNING_KEYS } from '@/shared/lib/planning'
import { invalidateVaultData } from '@/shared/lib/vault-data'

const emptyContact = (name: string): ContactDraft => ({
  name,
  kind: 'company',
  note: '',
  accounts: [],
  group: '',
})

/** The company contact of a home: made from a name, linked to the home (its `contact_id`), and the past payments pointed at it. */
export function useRentCompany(item: MaybeRefOrGetter<UtilityItem | null | undefined>, store: MaybeRefOrGetter<Store>) {
  const { t } = useI18n()
  const queryClient = useQueryClient()
  const refresh = () => {
    void invalidateVaultData(queryClient)
    for (const queryKey of [['utilities'], ['contacts'], ['transactions'], ['rent-unlinked'], ...PLANNING_KEYS])
      void queryClient.invalidateQueries({ queryKey })
  }

  /** A new company contact; the caller links it with `link`. */
  const create = useMutation({
    mutationFn: (name: string) => call<Contact>('create_contact', { input: emptyContact(name) }),
    onSuccess: refresh,
    meta: {
      success: (data) => t('rentContract.companyCreated', { name: (data as Contact).name }),
      error: 'rentContract.companyFailed',
    },
  })

  /** Links `contactId` to the home at once (the card's one tap): every utility payment of the home names it. */
  const link = useMutation({
    mutationFn: (contactId: string | null) =>
      call<Store>('update_store', { input: storeUpdateInput(toValue(store), { contact_id: contactId }) }),
    onSuccess: refresh,
    meta: { success: 'rentContract.companyLinked', error: 'rentContract.companyFailed' },
  })

  const unlinked = useQuery({
    // no placeholder: another rent's count
    queryKey: computed(() => ['rent-unlinked', toValue(item)?.id, companyOf(toValue(store), toValue(item))]),
    queryFn: () => call<number>('get_rent_unlinked_payments', { id: toValue(item)?.id }),
    enabled: computed(() => Boolean(toValue(item) && companyOf(toValue(store), toValue(item)))),
  })

  const relink = useMutation({
    mutationFn: () => call<number>('relink_rent_payments', { id: toValue(item)?.id }),
    onSuccess: refresh,
    meta: {
      success: (count) => t('rentContract.relinked', { count: count as number }),
      error: 'rentContract.companyFailed',
    },
  })

  return { create, link, unlinked, relink }
}

/** The home's company: its own contact, else the one an older vault kept on the rent item. */
export const companyOf = (store: Store, item: UtilityItem | null | undefined): string | null =>
  store.contact_id ?? (item && 'housing' in item.kind ? item.kind.housing.contact_id : null)
