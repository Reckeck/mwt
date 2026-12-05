/** The fields the account settings edit; the rest stays as the account has it. */
export type StorePatch = Partial<Pick<Store, 'name' | 'note' | 'color' | 'purpose' | 'contact_id'>>

/**
 * `update_store` with the account's own values and the patch on top; `base` keeps remote edits of other fields. The
 * binding, custody and property are left out (`null` keeps them): the core refuses a field that is not the wallet's
 * own, such as a binding on a top-level bank (Q101). Liability, contact and collateral are replaced on every update, so
 * they go as they are.
 */
export function storeUpdateInput(store: Store, patch: StorePatch): UpdateStoreInput {
  return {
    id: store.id,
    name: patch.name ?? store.name,
    color: patch.color ?? store.color,
    note: patch.note ?? store.note,
    purpose: patch.purpose ?? store.purpose,
    binding: null,
    liability: store.liability,
    contact_id: patch.contact_id === undefined ? store.contact_id : patch.contact_id,
    custody: null,
    property: null,
    secured_by: store.secured_by,
    provider: null,
    base: store,
  }
}
