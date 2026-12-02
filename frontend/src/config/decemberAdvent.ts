export const DECEMBER_ADVENT_DAY_ONE_ID = "one-authoritative-owner-110";

export const isDecemberAdventSeason = (date = new Date()) =>
  date.getFullYear() === 2026 && date.getMonth() === 11;
