import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import CurriculumPath from "../components/CurriculumPath";
import { getLessonIndex } from "../content/lessonContent";
import { createProgressStore } from "../progress/progressFactory";

afterEach(cleanup);

it("opens Advent Day 1 from the queue without prior progress", () => {
  const lessons = getLessonIndex();
  const onOpenLesson = vi.fn();
  render(
    <CurriculumPath
      activeLessonId={lessons[0].id}
      lessons={lessons}
      onOpenLesson={onOpenLesson}
      progress={createProgressStore()}
    />,
  );

  fireEvent.click(screen.getByRole("button", { name: /The Authoritative World/ }));
  expect(screen.getByText("Open to all learners")).toBeTruthy();
  fireEvent.click(
    screen.getByRole("button", {
      name: "Open Advent lesson One authoritative owner",
    }),
  );

  expect(onOpenLesson).toHaveBeenCalledExactlyOnceWith(
    "one-authoritative-owner-110",
  );
  const dayTwoTitle = "Commands without self-appointed authority";
  expect(screen.getByText(dayTwoTitle)).toBeTruthy();
  expect(screen.queryByRole("button", { name: dayTwoTitle })).toBeNull();
});
