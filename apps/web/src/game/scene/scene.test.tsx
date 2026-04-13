import { render, screen } from "@testing-library/react";
import { test, expect } from "vitest";
import { Minimap } from "../ui/Minimap";

test("shows discovered zones on the minimap", () => {
  render(<Minimap zones={[{ id: 1, revealed: true, heated: false }]} />);

  expect(screen.getByLabelText(/zone-1/i)).toBeInTheDocument();
});
