import { expect, test } from "bun:test";
import { greet } from "./index";

test("greets by name", () => {
  expect(greet("world")).toBe("Hello, world");
});
