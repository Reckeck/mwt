import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { useI18n } from 'vue-i18n'

import { call } from '@/shared/api/ipc'
import { notify } from '@/shared/lib/notify'
import { STORE_TREE_QUERY_KEY } from '@/shared/lib/store-tree'
import { invalidateVaultData } from '@/shared/lib/vault-data'

import { type PropertyRentDraft, rentItemInput } from '../lib/property-rent'

/** What «Создать» sends: the account, and for a rented home its rent (created right after it). */
export interface NewAccountRequest {
  input: CreateStoreInput
  rent: PropertyRentDraft | null
}

/**
 * «Создать счёт» (board 388875): the new account with its opening sum. «Отменить» puts it into the archive — the
 * opening operation keeps it from being deleted, and an archived account counts nowhere.
 */
export function useAccountCreate(onCreated: (store: Store) => void) {
  const { t } = useI18n()
  const queryClient = useQueryClient()
  const refresh = () => {
    void invalidateVaultData(queryClient)
  }
  return useMutation({
    mutationFn: async ({ input, rent }: NewAccountRequest) => {
      const store = await call<Store>('create_store', { input })
      if (!rent) return store
      try {
        await call<UtilityItem>('create_utility_item', { input: rentItemInput(store, rent) })
      } catch (error) {
        notify.error(error, 'propertyRent.createFailed')
      }
      return store
    },
    onSuccess: async (store) => {
      refresh()
      // The new account's page opens once the wallet list knows it: quick add opened there at once starts on it, not on
      // the wallet remembered from before (Q63, found by an e2e order).
      await queryClient.refetchQueries({ queryKey: STORE_TREE_QUERY_KEY })
      onCreated(store)
    },
    meta: {
      success: (data) => t('newAccount.created', { name: (data as Store).name }),
      error: 'newAccount.failed',
      undo: async (data) => {
        await call<null>('archive_store', { id: (data as Store).id, archived: true })
        refresh()
      },
    },
  })
}
