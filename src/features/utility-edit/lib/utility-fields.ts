/** The units a meter usually counts in (Q89): offered under «Единица», any other text is fine too. */
export const METER_UNITS = ['кВт·ч', 'м³', 'Гкал', 'ед.'] as const

/** A unit that is only a number (`157.50`) is a price typed in the wrong row (Q89). */
export const unitIssue = (unit: string): boolean => /^[\s\d.,+-]+$/.test(unit.trim()) && /\d/.test(unit)
