import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import DailyHome from "../components/DailyHome";
import { getLessonIndex } from "../content/lessonContent";
import { createProgressStore } from "../progress/progressFactory";
import { getProgressSummary } from "../progress/progressSelectors";

const renderHomeAt = (date: Date) => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(date);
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
  return { onContinue, onOpenLesson };
};

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

it.each([new Date(2026, 11, 1), new Date(2026, 11, 31, 23, 59)])(
  "offers Advent Day 1 separately from Continue on %s",
  (date) => {
    const { onContinue, onOpenLesson } = renderHomeAt(date);

    expect(
      screen.getByRole("heading", { name: "December Advent Time!" }),
    ).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Start Day 1" }));
    expect(onOpenLesson).toHaveBeenCalledExactlyOnceWith(
      "one-authoritative-owner-110",
    );
    expect(onContinue).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Continue" }));
    expect(onContinue).toHaveBeenCalledTimes(1);
  },
);

it.each([
  new Date(2026, 10, 30, 23, 59),
  new Date(2027, 0, 1),
  new Date(2027, 11, 1),
])("hides the Advent banner outside December 2026 on %s", (date) => {
  renderHomeAt(date);

  expect(screen.queryByRole("button", { name: "Start Day 1" })).toBeNull();
});
