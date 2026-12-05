/** `What's new`: a move inside the month's bill, and the rent with its company entered once with the home. */
import type { WhatsNewEntry } from './whats-new.types'

export const WHATS_NEW_BILL_MOVE: WhatsNewEntry[] = [
  {
    id: 'billMove',
    date: '2026-12-05',
    points: [
      { key: 'move', route: 'wallet' },
      { key: 'rent', route: 'wallet' },
      { key: 'audit', route: 'wallet' },
    ],
  },
]
