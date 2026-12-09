import { useCallback, useEffect, useMemo, useState } from "react";
import {
  clearDraft,
  readDraft,
  saveDraft,
  type DraftRecord,
} from "../../storage/draftStore";
import type { Lesson } from "../../types/lesson";

const SAVE_DELAY_MS = 450;
const DEFAULT_EDITABLE_PATH = "src/lib.rs";

type DraftState = {
  code: string;
  lastSavedAt: string | null;
  saveError: string | null;
};

const getPrimaryEditableFile = (lesson: Lesson) =>
  lesson.files.find((file) => file.role === "editable") ?? {
    path: DEFAULT_EDITABLE_PATH,
    role: "editable" as const,
    content: lesson.starterCode,
  };

const getStarterDraftState = (lesson: Lesson): DraftState => ({
  code: getPrimaryEditableFile(lesson).content,
  lastSavedAt: null,
  saveError: null,
});

const draftRecordToState = (lesson: Lesson, draft: DraftRecord): DraftState => {
  const editableFile = getPrimaryEditableFile(lesson);

  return {
    code: draft.files[editableFile.path] ?? editableFile.content,
    lastSavedAt: draft.updatedAt,
    saveError: null,
  };
};

const getDraftState = (lesson: Lesson, draftId: string): DraftState => {
  const result = readDraft(draftId);

  if (!result.ok) {
    return {
      ...getStarterDraftState(lesson),
      saveError: result.reason,
    };
  }

  return result.record === null
    ? getStarterDraftState(lesson)
    : draftRecordToState(lesson, result.record);
};

const formatSavedAt = (savedAt: string | null, saveError: string | null) =>
  saveError
    ? `Draft not saved locally: ${saveError}.`
    :
    savedAt
      ? `Draft saved ${new Intl.DateTimeFormat(undefined, {
        hour: "numeric",
        minute: "2-digit",
      }).format(new Date(savedAt))}`
      : "Draft will save locally";

const draftPersistenceState = (
  result: { ok: true; record?: DraftRecord | null } | { ok: false; reason: string },
) => result.ok
    ? { savedAt: result.record?.updatedAt ?? null, error: null }
    : { savedAt: null, error: result.reason };

const persistDraft = (
  lesson: Lesson,
  draftId: string,
  code: string,
) => {
  if (code === getPrimaryEditableFile(lesson).content) {
    return draftPersistenceState(clearDraft(draftId));
  }

  return draftPersistenceState(
    saveDraft(draftId, code, getPrimaryEditableFile(lesson).path),
  );
};

export const useLessonDraft = (lesson: Lesson, draftId = lesson.id) => {
  const initialDraft = useMemo(() => getDraftState(lesson, draftId), [draftId, lesson]);

  const [code, setCode] = useState(initialDraft.code);
  const [revealedHints, setRevealedHints] = useState(0);
  const [lastSavedAt, setLastSavedAt] = useState(initialDraft.lastSavedAt);
  const [saveError, setSaveError] = useState<string | null>(initialDraft.saveError);

  useEffect(() => {
    const nextDraft = getDraftState(lesson, draftId);

    setCode(nextDraft.code);
    setLastSavedAt(nextDraft.lastSavedAt);
    setSaveError(nextDraft.saveError);
    setRevealedHints(0);
  }, [draftId, lesson]);

  useEffect(() => {
    const saveTimer = window.setTimeout(() => {
      const result = persistDraft(lesson, draftId, code);

      setLastSavedAt(result.savedAt);
      setSaveError(result.error);
    }, SAVE_DELAY_MS);

    return () => window.clearTimeout(saveTimer);
  }, [code, draftId, lesson]);

  const handleReset = useCallback(() => {
    const editableFile = getPrimaryEditableFile(lesson);
    const result = clearDraft(draftId);

    setCode(editableFile.content);
    setLastSavedAt(null);
    setSaveError(result.ok ? null : result.reason);
    setRevealedHints(0);
  }, [draftId, lesson]);

  const handleRevealHint = useCallback(() => {
    setRevealedHints((current) => Math.min(current + 1, lesson.hints.length));
  }, [lesson.hints.length]);

  return {
    code,
    filePath: getPrimaryEditableFile(lesson).path,
    revealedHints,
    saveStatus: formatSavedAt(lastSavedAt, saveError),
    setCode,
    handleReset,
    handleRevealHint,
  };
};
