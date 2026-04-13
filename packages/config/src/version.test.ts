import { describe, expect, it } from "vitest";
import { WORKSPACE_ID } from "./version";

describe("workspace smoke test", () => {
  it("loads shared packages through the workspace", () => {
    expect(WORKSPACE_ID).toBe("snowblowergame");
  });
});
