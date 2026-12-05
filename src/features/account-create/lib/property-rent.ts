/** The rent a new rented home is created with: its company and the first rent item (owner 05.12, rent entered once). */

export interface PropertyRentDraft {
  /** The company the rent is paid to; `''` = none. It becomes the home's `contact_id`. */
  contactId: string
  amount: string
  /** The day of the month the rent is paid; `null` until picked. */
  dueDay: number | null
  deposit: string
}

export type RentField = 'rentAmount' | 'rentDueDay' | 'rentDeposit'

export const emptyRentDraft = (): PropertyRentDraft => ({ contactId: '', amount: '', dueDay: null, deposit: '' })

/** Days before a contract ends that its reminder fires, when none is set (as `DEFAULT_REMIND_DAYS` in Rust). */
const REMIND_DAYS = 30

/**
 * The rent item of a created home: kind housing, the home's currency and the rent category the item sheet starts with.
 * The company is the home's (`Store.contact_id`), so the item does not keep a copy.
 */
export function rentItemInput(store: Store, rent: PropertyRentDraft): UtilityInput {
  return {
    name: store.name,
    active: true,
    kind: {
      housing: {
        amount: rent.amount.trim(),
        deposit: rent.deposit.trim() || null,
        due_day: rent.dueDay ?? 1,
        automation_id: null,
        contract_from: null,
        contract_to: null,
        remind_days: REMIND_DAYS,
        contact_id: null,
      },
    },
    currency: store.property?.currency ?? store.currency ?? '',
    property_id: store.id,
    store_id: null,
    category: 'rent_mortgage',
  }
}
