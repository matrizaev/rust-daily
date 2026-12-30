import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import DailyHome from "../components/DailyHome";
import { getLessonIndex } from "../content/lessonContent";
import { createProgressStore } from "../progress/progressFactory";
import { getProgressSummary } from "../progress/progressSelectors";

it("keeps Continue focused on the current lesson without the seasonal promotion", () => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 11, 30));
  const lessons = getLessonIndex();
  const progress = createProgressStore();
  const onContinue = vi.fn();
  const onOpenLesson = vi.fn();
  render(
    <DailyHome
      lesson={lessons[0]}
      lessons={lessons}
      concept={null}
      progress={progress}
      summary={getProgressSummary(progress)}
      onContinue={onContinue}
      onOpenLesson={onOpenLesson}
      onOpenSettings={vi.fn()}
    />,
  );

  expect(screen.queryByRole("button", { name: "Start Day 1" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Continue" }));
  expect(onContinue).toHaveBeenCalledTimes(1);
  expect(onOpenLesson).not.toHaveBeenCalled();
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});
