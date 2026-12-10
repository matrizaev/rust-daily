import { afterEach, describe, expect, it, vi } from "vitest";
import { getCurrentStreak, hasCompletionToday, toLocalDate } from "../progress/date";
import {
  getLessonCompletion,
  getProgressSummary,
} from "../progress/progressSelectors";
import {
  ensureLessonAttempt,
  isProgressStore,
  loadProgress,
  normalizeProgressStore,
  recordHintReveal,
  recordLessonCompletion,
  recordValidationAttempt,
  readProgress,
  resetProgress,
} from "../progress/progressStore";
import { selectDailyLesson } from "../progression/selectDailyLesson";
import type { LessonIndexEntry } from "../types/lesson";
import type { ProgressStore } from "../types/progress";
import type { LessonCompletion } from "../types/progress";

const progress = (
  completions: ProgressStore["completions"] = [],
): ProgressStore => ({
  version: 2,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  attempts: [],
  completions,
} as unknown as ProgressStore);

const completion = (
  lessonId: string,
  localDate: string,
  conceptId = "ownership",
): LessonCompletion => ({
  lessonId,
  conceptId,
  completedAt: `${localDate}T12:00:00.000Z`,
  localDate,
  timezoneOffsetMinutes: 0,
} as LessonCompletion);

const lesson = (id: string, order: number): LessonIndexEntry => ({
  schemaVersion: 2,
  id,
  arcId: "arc",
  arcTitle: "Arc",
  order,
  day: order,
  arcLength: 3,
  title: `Lesson ${order}`,
  conceptId: "ownership",
  difficulty: "easy",
  estimatedMinutes: 5,
  scenario: "Scenario",
});

afterEach(() => {
  vi.useRealTimers();
  window.localStorage.clear();
});

describe("date progress helpers", () => {
  it("formats local dates and detects today's completion", () => {
    const now = new Date(2026, 6, 9, 8, 30);

    expect(toLocalDate(now)).toBe("2026-07-09");
    expect(hasCompletionToday([completion("lesson-1", "2026-07-09")], now))
      .toBe(true);
    expect(hasCompletionToday([completion("lesson-1", "2026-07-08")], now))
      .toBe(false);
  });

  it("counts streak from today or yesterday only", () => {
    const now = new Date(2026, 6, 11, 8, 30);

    expect(
      getCurrentStreak(
        [
          completion("lesson-1", "2026-07-11"),
          completion("lesson-2", "2026-07-10"),
          completion("lesson-3", "2026-07-08"),
        ],
        now,
      ),
    ).toBe(2);
    expect(getCurrentStreak([completion("lesson-1", "2026-07-10")], now)).toBe(1);
    expect(getCurrentStreak([completion("lesson-1", "2026-07-09")], now)).toBe(0);
  });
});

describe("progress selectors", () => {
  it("summarizes completed lessons, concepts, and today state", () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(2026, 6, 11, 12, 0));

    const store = progress([
      completion("lesson-1", "2026-07-10"),
      completion("lesson-2", "2026-07-11", "errors"),
    ]);

    expect(getProgressSummary(store)).toEqual({
      currentStreak: 2,
      completedToday: true,
      completedLessons: 2,
      conceptsIntroduced: 2,
    });
    expect(getLessonCompletion(store, "lesson-2")).toMatchObject({
      lessonId: "lesson-2",
    });
    expect(getLessonCompletion(store, "missing")).toBeNull();
  });
});

describe("progress store", () => {
  it("loads empty progress and rejects malformed progress records", () => {
    expect(loadProgress()).toMatchObject({
      version: 2,
      attempts: [],
      completions: [],
    });
    expect(isProgressStore({ version: 1 })).toBe(false);
    expect(isProgressStore(progress())).toBe(true);
  });

  it("rejects contradictory attempts, invalid calendar dates, and negative counters", () => {
    const completedAt = "2026-07-11T12:00:00.000Z";
    const validAttempt = {
      lessonId: "lesson-1",
      startedAt: "2026-07-11T11:00:00.000Z",
      validationAttempts: 1,
      hintsRevealed: 0,
    };
    const valid = {
      ...progress(),
      attempts: [validAttempt],
      completions: [completion("lesson-1", "2026-07-11")],
    } as ProgressStore;

    expect(isProgressStore(valid)).toBe(true);
    expect(isProgressStore({
      ...valid,
      attempts: [validAttempt, validAttempt],
    })).toBe(false);
    expect(isProgressStore({
      ...valid,
      attempts: [{ ...validAttempt, validationAttempts: -1 }],
    })).toBe(false);
    expect(isProgressStore({
      ...valid,
      completions: [{ ...valid.completions[0], localDate: "2026-02-31" }],
    })).toBe(false);
    expect(isProgressStore({ ...valid, createdAt: "1" })).toBe(false);
  });

  it("migrates v1 activity while preserving attempts and completions", () => {
    const completedAt = "2026-07-11T12:00:00.000Z";
    const v1 = {
      version: 1,
      createdAt: "2026-07-11T11:00:00.000Z",
      updatedAt: completedAt,
      attempts: [{
        id: "lesson-1:legacy",
        lessonId: "lesson-1",
        startedAt: "2026-07-11T11:00:00.000Z",
        completedAt,
        status: "completed",
        validationAttempts: 3,
        hintsRevealed: 2,
        durationSeconds: 3600,
      }],
      completions: [completion("lesson-1", "2026-07-11")],
      concepts: {
        ownership: {
          conceptId: "ownership",
          state: "introduced",
          completedLessons: 1,
          successfulReviews: 0,
          lastPracticedAt: completedAt,
          nextReviewAt: null,
        },
      },
    };

    expect(normalizeProgressStore(v1)).toEqual({
      version: 2,
      createdAt: v1.createdAt,
      updatedAt: v1.updatedAt,
      attempts: [{
        lessonId: "lesson-1",
        startedAt: "2026-07-11T11:00:00.000Z",
        validationAttempts: 3,
        hintsRevealed: 2,
      }],
      completions: v1.completions,
    });

    window.localStorage.setItem("rust-daily:v1:progress", JSON.stringify(v1));
    expect(readProgress()).toMatchObject({
      ok: true,
      progress: {
        version: 2,
        attempts: [{
          lessonId: "lesson-1",
          validationAttempts: 3,
          hintsRevealed: 2,
        }],
        completions: v1.completions,
      },
    });

    recordValidationAttempt("lesson-1", new Date(completedAt));
    expect(JSON.parse(
      window.localStorage.getItem("rust-daily:v1:progress") ?? "{}",
    )).toMatchObject({
      version: 2,
      attempts: [{
        lessonId: "lesson-1",
        validationAttempts: 4,
        hintsRevealed: 2,
      }],
      completions: v1.completions,
    });
  });

  it("does not overwrite invalid persisted progress during an update", () => {
    const invalid = "{not-json";
    window.localStorage.setItem("rust-daily:v1:progress", invalid);

    expect(readProgress()).toMatchObject({ ok: false, reason: "invalid" });
    expect(recordValidationAttempt("lesson-1")).toMatchObject({
      ok: false,
      reason: "invalid",
    });
    expect(window.localStorage.getItem("rust-daily:v1:progress")).toBe(invalid);
  });

  it("records attempts, validation count, hints, and completions", () => {
    const started = new Date("2026-07-11T10:00:00.000Z");
    const completed = new Date("2026-07-11T10:01:30.000Z");

    ensureLessonAttempt("lesson-1", started);
    recordValidationAttempt("lesson-1", started);
    recordHintReveal("lesson-1", 2, started);
    recordHintReveal("lesson-1", 1, started);

    const firstCompletion = recordLessonCompletion(
      {
        ...lesson("lesson-1", 1),
        instructions: "Do work",
        files: [],
        hints: [],
        completionExplanation: "Done",
        validation: { mode: "self-check" },
      },
      completed,
    );

    expect(firstCompletion.completedNow).toBe(true);
    expect(firstCompletion.progress.attempts[0]).toMatchObject({
      lessonId: "lesson-1",
      validationAttempts: 1,
      hintsRevealed: 2,
    });
    expect(firstCompletion.progress.completions).toHaveLength(1);

    const duplicate = recordLessonCompletion(
      {
        ...lesson("lesson-1", 1),
        instructions: "Do work",
        files: [],
        hints: [],
        completionExplanation: "Done",
        validation: { mode: "self-check" },
      },
      completed,
    );

    expect(duplicate.completedNow).toBe(false);
    expect(duplicate.progress.completions).toHaveLength(1);

    resetProgress();
    expect(loadProgress().attempts).toEqual([]);
  });
});

describe("daily lesson selection", () => {
  it("chooses the first incomplete lesson by order", () => {
    const lessons = [lesson("lesson-2", 2), lesson("lesson-1", 1)];

    expect(selectDailyLesson(lessons, progress()).id).toBe("lesson-1");
    expect(
      selectDailyLesson(lessons, progress([completion("lesson-1", "2026-07-11")]))
        .id,
    ).toBe("lesson-2");
  });

  it("rotates completed lessons by day index", () => {
    const lessons = [lesson("lesson-1", 1), lesson("lesson-2", 2)];
    const completed = progress([
      completion("lesson-1", "2026-07-10"),
      completion("lesson-2", "2026-07-10"),
    ]);

    expect(selectDailyLesson(lessons, completed, new Date("2026-01-01")).id).toBe(
      "lesson-1",
    );
    expect(selectDailyLesson(lessons, completed, new Date("2026-01-02")).id).toBe(
      "lesson-2",
    );
  });
});
