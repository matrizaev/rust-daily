import type {
  LessonAttempt,
  LessonCompletion,
} from "../types/progress";
import {
  hasStringFields,
  isIsoDate,
  isLocalDate,
  isNonNegativeInteger,
  isNumber,
  isRecord,
} from "./progressFieldGuards";

const attemptValidators = [
  (value: Record<string, unknown>) =>
    hasStringFields(value, ["lessonId"]) && isIsoDate(value.startedAt),
  (value: Record<string, unknown>) =>
    [
      "validationAttempts",
      "hintsRevealed",
    ].every((field) => isNonNegativeInteger(value[field])),
];

const hasAttemptFields = (value: Record<string, unknown>) =>
  attemptValidators.every((validator) => validator(value));

export const isLessonAttempt = (value: unknown): value is LessonAttempt =>
  isRecord(value) && hasAttemptFields(value);

export const isLessonCompletion = (
  value: unknown,
): value is LessonCompletion =>
  isRecord(value) &&
  hasStringFields(value, ["lessonId", "conceptId"]) &&
  isIsoDate(value.completedAt) &&
  isLocalDate(value.localDate) &&
  isNumber(value.timezoneOffsetMinutes) &&
  Number.isInteger(value.timezoneOffsetMinutes) &&
  value.timezoneOffsetMinutes >= -14 * 60 &&
  value.timezoneOffsetMinutes <= 14 * 60;
