import type { Lesson } from "../types/lesson";
import type {
  ProgressStore,
} from "../types/progress";
import { toLocalDate } from "./date";
import { updateProgress } from "./progressPersistence";
import {
  nonNegativeInteger,
  nowIso,
  progressConceptId,
  progressLessonId,
} from "./progressPrimitives";

const touch = (progress: ProgressStore, now: Date): ProgressStore => ({
  ...progress,
  updatedAt: nowIso(now),
});

const createAttempt = (lessonId: string, now: Date) => ({
  lessonId: progressLessonId(lessonId),
  startedAt: nowIso(now),
  validationAttempts: nonNegativeInteger(0),
  hintsRevealed: nonNegativeInteger(0),
});

const getAttemptIndex = (progress: ProgressStore, lessonId: string) =>
  progress.attempts.findIndex((attempt) => attempt.lessonId === lessonId);

const ensureAttempt = (
  progress: ProgressStore,
  lessonId: string,
  now: Date,
) => {
  if (getAttemptIndex(progress, lessonId) >= 0) {
    return progress;
  }

  return {
    ...progress,
    attempts: [...progress.attempts, createAttempt(lessonId, now)],
  };
};

const updateAttempt = (
  progress: ProgressStore,
  lessonId: string,
  update: (
    attempt: ProgressStore["attempts"][number],
  ) => ProgressStore["attempts"][number],
) => {
  const index = getAttemptIndex(progress, lessonId);

  return {
    ...progress,
    attempts: progress.attempts.map((attempt, attemptIndex) =>
      attemptIndex === index ? update(attempt) : attempt,
    ),
  };
};

const hasCompletion = (progress: ProgressStore, lessonId: string) =>
  progress.completions.some((completion) => completion.lessonId === lessonId);

export const ensureLessonAttempt = (lessonId: string, now = new Date()) =>
  updateProgress((progress) =>
    touch(ensureAttempt(progress, lessonId, now), now),
  );

export const recordValidationAttempt = (lessonId: string, now = new Date()) =>
  updateProgress((progress) =>
    touch(
      updateAttempt(
        ensureAttempt(progress, lessonId, now),
        lessonId,
        (attempt) => ({
          ...attempt,
          validationAttempts: nonNegativeInteger(attempt.validationAttempts + 1),
        }),
      ),
      now,
    ),
  );

export const recordHintReveal = (
  lessonId: string,
  hintsRevealed: number,
  now = new Date(),
) =>
  updateProgress((progress) =>
    touch(
      updateAttempt(
        ensureAttempt(progress, lessonId, now),
        lessonId,
        (attempt) => ({
          ...attempt,
          hintsRevealed: nonNegativeInteger(Math.max(attempt.hintsRevealed, hintsRevealed)),
        }),
      ),
      now,
    ),
  );

export const recordLessonCompletion = (
  lesson: Lesson,
  now = new Date(),
) => {
  let completedNow = false;
  const result = updateProgress((current) => {
    const withAttempt = ensureAttempt(current, lesson.id, now);

    if (hasCompletion(withAttempt, lesson.id)) {
      return touch(withAttempt, now);
    }

    completedNow = true;
    const completedAt = nowIso(now);

    return touch(
      {
        ...withAttempt,
        completions: [
          ...withAttempt.completions,
          {
            lessonId: progressLessonId(lesson.id),
            conceptId: progressConceptId(lesson.conceptId),
            completedAt,
            localDate: toLocalDate(now),
            timezoneOffsetMinutes: now.getTimezoneOffset(),
          },
        ],
      },
      now,
    );
  });

  return {
    completedNow,
    progress: result.progress,
    persistence: result.ok ? { ok: true as const } : result,
  };
};
