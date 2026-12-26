import { describe, expect, test } from "bun:test";
import { OverlayStack } from "../src/overlayStack";

describe("topmost overlay focus stack (JWD-087)", () => {
  test("Escape closes only the topmost overlay in LIFO order", () => {
    const stack = new OverlayStack();
    const closed: string[] = [];

    stack.push({ id: "outer", onClose: () => { closed.push("outer"); stack.remove("outer"); } });
    stack.push({ id: "inner", onClose: () => { closed.push("inner"); stack.remove("inner"); } });

    expect(stack.isTopmost("inner")).toBe(true);
    expect(stack.isTopmost("outer")).toBe(false);

    expect(stack.handleEscape()).toBe(true);
    expect(closed).toEqual(["inner"]);
    expect(stack.isTopmost("outer")).toBe(true);

    expect(stack.handleEscape()).toBe(true);
    expect(closed).toEqual(["inner", "outer"]);
    expect(stack.size()).toBe(0);
    expect(stack.handleEscape()).toBe(false);
  });

  test("removing an underlying overlay preserves topmost ownership", () => {
    const stack = new OverlayStack();
    const removeFirst = stack.push({ id: "first", onClose: () => {} });
    stack.push({ id: "second", onClose: () => {} });

    removeFirst();
    expect(stack.size()).toBe(1);
    expect(stack.isTopmost("second")).toBe(true);
  });
});
