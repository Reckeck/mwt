import { utilityInputOf } from '@/shared/lib/utility-input'

/** The item as the core stores it, with the metered formula replaced; `null` for an item that is not a meter. */
export function fitDraft(item: UtilityItem, formula: string): UtilityInput | null {
  if (!('metered' in item.kind)) return null
  const input = utilityInputOf(item)
  return { ...input, kind: { metered: { ...item.kind.metered, formula } } }
}
