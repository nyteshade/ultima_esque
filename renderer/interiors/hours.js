// @ts-check

/**
 * Says whether an hour of the day falls inside a stretch of it. The stretch may run past
 * midnight: `[17, 1]` is from five in the evening until one in the morning.
 *
 * @param {number} hour - The hour, 0–24.
 * @param {[number, number] | undefined} hours - When the stretch starts and ends. With
 *   none given, every hour is inside.
 * @returns {boolean} True from the start up to, but not at, the end.
 */
export function withinHours(hour, hours) {
  if (!hours) {
    return true
  }

  const [from, to] = hours

  return from <= to ? hour >= from && hour < to : hour >= from || hour < to
}

/**
 * Says how much of a settlement is abed at an hour of the night: nobody until half past
 * midnight, everybody an hour later, and up again over the hour before half past five.
 *
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {number} 0 with everyone up, 1 with everyone asleep.
 */
export function abed(hour) {
  return Math.min(1, Math.max(0, Math.min(hour - 0.5, 5.5 - hour)))
}
