import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Concept, Lesson } from "../types/lesson";
import { LessonCompletion, LessonScreen } from "../components/LessonScreen";
import { loadProgress, recordLessonCompletion } from "../progress/progressStore";

const lesson: Lesson = {
    schemaVersion: 2,
    id: "shared-score",
    arcId: "playground",
    arcTitle: "Playground",
    order: 1,
    day: 1,
    arcLength: 1,
    title: "Create a score type",
    conceptId: "newtypes",
    difficulty: "easy",
    estimatedMinutes: 5,
    scenario: "A game needs a dedicated score type.",
    instructions: "Add the score type.",
    starterCode: "pub struct Score(pub u32);\n",
    files: [{
        path: "src/lib.rs",
        role: "editable",
        content: "pub struct Score(pub u32);\n",
    }],
    hints: [{ level: 1, body: "Use a tuple struct." }],
    completionExplanation: "The score now has a distinct type.",
    validation: { mode: "self-check" },
};

const lessonProgress = {
    completedNow: true,
    completion: null,
} as ReturnType<typeof import("../components/lesson/useLessonProgress").useLessonProgress>;

const concept: Concept = {
    id: "newtypes",
    name: "Newtypes",
    description: "Define distinct types.",
    prerequisites: [],
    difficulty: ["easy"],
    lessonIds: [lesson.id],
    tags: [],
    masteryThreshold: 2,
};

afterEach(() => {
    cleanup();
    window.localStorage.clear();
});

describe("LessonCompletion", () => {
    it("shows Playground success and explanation without a stored completion", () => {
        render(
            <LessonCompletion
                isPlayground
                lesson={lesson}
                lessonProgress={lessonProgress}
                onReturnHome={vi.fn()}
            />,
        );

        expect(screen.getByRole("heading", { name: "Checks passed" })).toBeTruthy();
        expect(screen.getByText(lesson.completionExplanation)).toBeTruthy();
        expect(screen.queryByText(/Completed on/)).toBeNull();
    });

    it("does not show an incomplete curriculum lesson", () => {
        render(
            <LessonCompletion
                isPlayground={false}
                lesson={lesson}
                lessonProgress={{
                    ...lessonProgress,
                    completedNow: false,
                }}
                onReturnHome={vi.fn()}
            />,
        );

        expect(screen.queryByText(lesson.completionExplanation)).toBeNull();
    });
});

describe("LessonScreen completion navigation", () => {
    it("uses the current lesson's stored completion to show next lesson navigation", () => {
        expect(recordLessonCompletion(lesson, concept).completedNow).toBe(true);
        const progress = loadProgress();
        const onOpenLesson = vi.fn();
        const props = {
            lesson,
            concept,
            progress,
            editorFontSize: 14,
            nextLessonId: "next-lesson",
            onOpenLesson,
            onOpenSettings: vi.fn(),
            onProgressChange: vi.fn(),
            onReturnHome: vi.fn(),
        };
        const { rerender } = render(<LessonScreen {...props} />);

        fireEvent.click(screen.getByRole("button", { name: "Go to next lesson" }));
        expect(onOpenLesson).toHaveBeenCalledWith("next-lesson");

        rerender(<LessonScreen {...props} lesson={{ ...lesson, id: "other-lesson" }} />);
        expect(screen.queryByRole("button", { name: "Go to next lesson" })).toBeNull();

        rerender(<LessonScreen {...props} isPlayground />);
        expect(screen.queryByRole("button", { name: "Go to next lesson" })).toBeNull();
    });
});