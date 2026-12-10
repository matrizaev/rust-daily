import type {
  LessonAttempt,
  LessonCompletion,
  ProgressStore,
} from "../types/progress";
import {
  isLessonAttempt,
  isLessonCompletion,
} from "./progressEntryValidation";
import {
  hasStringFields,
  isArrayOf,
  isIsoDate,
  isNonNegativeInteger,
  isRecord,
} from "./progressFieldGuards";

const hasProgressTimestamps = (value: Record<string, unknown>) =>
  isIsoDate(value.createdAt) && isIsoDate(value.updatedAt);

const hasProgressCollections = (value: Record<string, unknown>) =>
  isArrayOf(value.attempts, isLessonAttempt) &&
  isArrayOf(value.completions, isLessonCompletion);

const hasCurrentProgressFields = (value: Record<string, unknown>) =>
  value.version === 2 &&
  hasProgressTimestamps(value) &&
  hasProgressCollections(value);

const hasUniqueLessonRecords = (
  attempts: LessonAttempt[],
  completions: LessonCompletion[],
) => {
  const attemptLessonIds = new Set(attempts.map((attempt) => attempt.lessonId));
  const completionLessonIds = new Set(
    completions.map((completion) => completion.lessonId),
  );

  return (
    attemptLessonIds.size === attempts.length &&
    completionLessonIds.size === completions.length &&
    completions.every((completion) => attemptLessonIds.has(completion.lessonId))
  );
};

export const isProgressStore = (value: unknown): value is ProgressStore =>
  isRecord(value) &&
  hasCurrentProgressFields(value) &&
  hasUniqueLessonRecords(
    value.attempts as LessonAttempt[],
    value.completions as LessonCompletion[],
  );

type LegacyLessonAttempt = LessonAttempt & {
  id: string;
  completedAt: string | null;
  durationSeconds: number;
  status: "in_progress" | "completed";
};

const hasLegacyAttemptTimes = (value: Record<string, unknown>) =>
  (value.status === "in_progress" && value.completedAt === null) ||
  (value.status === "completed" && isIsoDate(value.completedAt));

const legacyAttemptValidators = [
  (value: Record<string, unknown>) =>
    hasStringFields(value, ["id", "lessonId"]) && isIsoDate(value.startedAt),
  (value: Record<string, unknown>) =>
    ["validationAttempts", "hintsRevealed", "durationSeconds"].every(
      (field) => isNonNegativeInteger(value[field]),
    ),
  hasLegacyAttemptTimes,
];

const isLegacyLessonAttempt = (value: unknown): value is LegacyLessonAttempt =>
  isRecord(value) &&
  legacyAttemptValidators.every((validator) => validator(value));

type LegacyConceptProgress = {
  conceptId: string;
  completedLessons: number;
  successfulReviews: number;
  state: string;
  lastPracticedAt: string | null;
  nextReviewAt: string | null;
};

const LEGACY_CONCEPT_STATES = new Set([
  "locked",
  "introduced",
  "practicing",
  "comfortable",
  "review_due",
  "mastered",
]);

const legacyConceptValidators = [
  (value: Record<string, unknown>) => hasStringFields(value, ["conceptId"]),
  (value: Record<string, unknown>) =>
    ["completedLessons", "successfulReviews"].every(
      (field) => isNonNegativeInteger(value[field]),
    ),
  (value: Record<string, unknown>) =>
    typeof value.state === "string" && LEGACY_CONCEPT_STATES.has(value.state),
  (value: Record<string, unknown>) =>
    (value.lastPracticedAt === null || isIsoDate(value.lastPracticedAt)) &&
    (value.nextReviewAt === null || isIsoDate(value.nextReviewAt)),
];

const isLegacyConceptProgress = (
  value: unknown,
): value is LegacyConceptProgress =>
  isRecord(value) &&
  legacyConceptValidators.every((validator) => validator(value));

type LegacyProgressStore = {
  version: 1;
  createdAt: ProgressStore["createdAt"];
  updatedAt: ProgressStore["updatedAt"];
  attempts: LegacyLessonAttempt[];
  completions: LessonCompletion[];
  concepts: Record<string, LegacyConceptProgress>;
};

const hasLegacyProgressFields = (value: Record<string, unknown>) =>
  value.version === 1 &&
  hasProgressTimestamps(value) &&
  isArrayOf(value.attempts, isLegacyLessonAttempt) &&
  isArrayOf(value.completions, isLessonCompletion) &&
  isRecord(value.concepts) &&
  Object.values(value.concepts).every(isLegacyConceptProgress);

const hasValidLegacyAttemptTimes = (attempts: LegacyLessonAttempt[]) =>
  attempts.every((attempt) =>
    attempt.status === "in_progress" ||
    new Date(attempt.startedAt) <= new Date(attempt.completedAt as string),
  );

const hasMatchingLegacyCompletions = (
  attempts: LegacyLessonAttempt[],
  completions: LessonCompletion[],
) =>
  completions.every((completion) =>
    attempts.some(
      (attempt) =>
        attempt.lessonId === completion.lessonId &&
        attempt.status === "completed" &&
        attempt.completedAt === completion.completedAt,
    ),
  );

const hasMatchingLegacyConceptReferences = (
  concepts: Record<string, LegacyConceptProgress>,
  completions: LessonCompletion[],
) =>
  Object.entries(concepts).every(
    ([conceptId, concept]) => concept.conceptId === conceptId,
  ) &&
  completions.every(
    (completion) => concepts[completion.conceptId] !== undefined,
  );

const hasMatchingLegacyConceptCounts = (
  concepts: Record<string, LegacyConceptProgress>,
  completions: LessonCompletion[],
) =>
  Object.values(concepts).every(
    (concept) =>
      concept.completedLessons ===
      completions.filter(
        (completion) => completion.conceptId === concept.conceptId,
      ).length,
  );

const isLegacyProgressStore = (value: unknown): value is LegacyProgressStore => {
  if (!isRecord(value) || !hasLegacyProgressFields(value)) {
    return false;
  }

  const attempts = value.attempts as LegacyLessonAttempt[];
  const completions = value.completions as LessonCompletion[];
  const concepts = value.concepts as Record<string, LegacyConceptProgress>;
  return (
    hasUniqueLessonRecords(attempts, completions) &&
    new Set(attempts.map((attempt) => attempt.id)).size === attempts.length &&
    hasValidLegacyAttemptTimes(attempts) &&
    hasMatchingLegacyCompletions(attempts, completions) &&
    hasMatchingLegacyConceptReferences(concepts, completions) &&
    hasMatchingLegacyConceptCounts(concepts, completions)
  );
};

const migrateProgressStore = (value: LegacyProgressStore): ProgressStore => ({
  version: 2,
  createdAt: value.createdAt,
  updatedAt: value.updatedAt,
  attempts: value.attempts.map((attempt) => ({
    lessonId: attempt.lessonId,
    startedAt: attempt.startedAt,
    validationAttempts: attempt.validationAttempts,
    hintsRevealed: attempt.hintsRevealed,
  })),
  completions: value.completions,
});

/** Validates v2 progress or migrates a valid v1 store without losing user activity. */
export const normalizeProgressStore = (value: unknown): ProgressStore | null => {
  if (isProgressStore(value)) {
    return value;
  }

  return isLegacyProgressStore(value) ? migrateProgressStore(value) : null;
};
