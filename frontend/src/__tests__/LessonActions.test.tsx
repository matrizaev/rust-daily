import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import LessonActions from "../components/LessonActions";
import type { ValidationStatus } from "../types/validation";

const renderLessonActions = (
  checkStatus: ValidationStatus | null,
  nextLessonId: string | null = "next-lesson-002",
  onOpenLesson = vi.fn(),
  isCompleted = false,
  isChecking = false,
) => {
  render(
    <LessonActions
      canCheck
      canRevealHint
      checkStatus={checkStatus}
      isChecking={isChecking}
      isCompleted={isCompleted}
      nextLessonId={nextLessonId}
      onCheck={() => undefined}
      onOpenLesson={onOpenLesson}
      onReset={() => undefined}
      onRevealHint={() => undefined}
    />,
  );

  return onOpenLesson;
};

afterEach(() => {
  cleanup();
});

describe("LessonActions", () => {
  it.each(["passed", "self_check"] as const)(
    "shows next lesson navigation after %s check",
    (checkStatus) => {
      const onOpenLesson = renderLessonActions(checkStatus);

      fireEvent.click(screen.getByRole("button", { name: "Go to next lesson" }));

      expect(onOpenLesson).toHaveBeenCalledWith("next-lesson-002");
    },
  );

  it.each([null, "failed"] as const)(
    "hides next lesson navigation when check status is %s",
    (checkStatus) => {
      renderLessonActions(checkStatus);

      expect(
        screen.queryByRole("button", { name: "Go to next lesson" }),
      ).toBeNull();
    },
  );

  it.each([
    [null, false],
    ["failed", false],
    [null, true],
  ] as const)(
    "shows navigation for a completed lesson with status %s and checking %s",
    (checkStatus, isChecking) => {
      const onOpenLesson = renderLessonActions(
        checkStatus,
        "next-lesson-002",
        vi.fn(),
        true,
        isChecking,
      );

      fireEvent.click(screen.getByRole("button", { name: "Go to next lesson" }));

      expect(onOpenLesson).toHaveBeenCalledWith("next-lesson-002");
    },
  );

  it("hides next lesson navigation when no lesson follows", () => {
    renderLessonActions("passed", null, vi.fn(), true);

    expect(
      screen.queryByRole("button", { name: "Go to next lesson" }),
    ).toBeNull();
  });
});
