declare const progressBrand: unique symbol;
type Brand<Value, Name extends string> = Value & { readonly [progressBrand]: Name };

/** Branded lesson identifier stored in progress data. */
export type ProgressLessonId = Brand<string, "ProgressLessonId">;
/** Branded concept identifier stored in progress data. */
export type ProgressConceptId = Brand<string, "ProgressConceptId">;
/** ISO-8601 UTC timestamp string. */
export type IsoTimestamp = Brand<string, "IsoTimestamp">;
/** Local calendar date in `YYYY-MM-DD` form. */
export type LocalDate = Brand<string, "LocalDate">;
/** Number validated as a non-negative integer. */
export type NonNegativeInteger = Brand<number, "NonNegativeInteger">;

type LessonAttemptBase = {
  lessonId: ProgressLessonId;
  startedAt: IsoTimestamp;
  validationAttempts: NonNegativeInteger;
  hintsRevealed: NonNegativeInteger;
};

/** Attempt record for one lesson. */
export type LessonAttempt = LessonAttemptBase;

/** Completion record used for streaks, summaries, and concept progress. */
export type LessonCompletion = {
  lessonId: ProgressLessonId;
  conceptId: ProgressConceptId;
  completedAt: IsoTimestamp;
  localDate: LocalDate;
  timezoneOffsetMinutes: number;
};

/** Versioned browser-local progress store. */
export type ProgressStore = {
  version: 2;
  createdAt: IsoTimestamp;
  updatedAt: IsoTimestamp;
  attempts: LessonAttempt[];
  completions: LessonCompletion[];
};
