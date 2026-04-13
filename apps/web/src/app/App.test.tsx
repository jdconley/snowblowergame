import { render, screen } from "@testing-library/react";
import { test, expect } from "vitest";

test("renders fps and ping counters", async () => {
  const module = await import("../ui/DebugHud").catch(() => null);

  expect(module?.DebugHud).toBeDefined();

  if (!module?.DebugHud) {
    return;
  }

  render(<module.DebugHud fps={120} pingMs={24} tickMs={3} botCount={2} playerCount={4} />);

  expect(screen.getByText(/120 fps/i)).toBeInTheDocument();
  expect(screen.getByText(/24 ms/i)).toBeInTheDocument();
});
