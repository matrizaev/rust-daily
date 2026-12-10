import { useCallback, useEffect, useRef, useState } from "react";
import {
  clearDraft,
  readDraft,
  saveDraft,
  type DraftRecord,
} from "../../storage/draftStore";
import type { Lesson } from "../../types/lesson";

const SAVE_DELAY_MS = 450;

type DraftState = {
  code: string;
  lastSavedAt: string | null;
  saveError: string | null;
};

const getPrimaryEditableFile = (lesson: Lesson) => {
  const editableFile = lesson.files.find((file) => file.role === "editable");

  if (!editableFile) {
    throw new Error(`Lesson ${lesson.id} has no editable file.`);
  }

  return editableFile;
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
  editableFile: Lesson["files"][number],
  draftId: string,
  code: string,
) => {
  if (code === editableFile.content) {
    return draftPersistenceState(clearDraft(draftId));
  }

  return draftPersistenceState(
    saveDraft(draftId, code, editableFile.path),
  );
};

export const useLessonDraft = (lesson: Lesson, draftId = lesson.id) => {
  const editableFile = getPrimaryEditableFile(lesson);
  const draftIdentity = `${draftId}\u0000${editableFile.path}\u0000${editableFile.content}`;
  const [initialDraft] = useState(() => getDraftState(lesson, draftId));
  const activeIdentityRef = useRef(draftIdentity);

  const [code, setCode] = useState(initialDraft.code);
  const [revealedHints, setRevealedHints] = useState(0);
  const [lastSavedAt, setLastSavedAt] = useState(initialDraft.lastSavedAt);
  const [saveError, setSaveError] = useState<string | null>(initialDraft.saveError);

  useEffect(() => {
    if (activeIdentityRef.current === draftIdentity) {
      return;
    }

    activeIdentityRef.current = draftIdentity;
    const nextDraft = getDraftState(lesson, draftId);

    setCode(nextDraft.code);
    setLastSavedAt(nextDraft.lastSavedAt);
    setSaveError(nextDraft.saveError);
    setRevealedHints(0);
  }, [draftId, draftIdentity, lesson]);

  useEffect(() => {
    const saveTimer = window.setTimeout(() => {
      const result = persistDraft(editableFile, draftId, code);

      setLastSavedAt(result.savedAt);
      setSaveError(result.error);
    }, SAVE_DELAY_MS);

    return () => window.clearTimeout(saveTimer);
  }, [code, draftId, editableFile]);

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
    filePath: editableFile.path,
    revealedHints,
    saveStatus: formatSavedAt(lastSavedAt, saveError),
    setCode,
    handleReset,
    handleRevealHint,
  };
};
