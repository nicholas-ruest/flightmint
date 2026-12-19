import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

describe("repository evidence", () => {
  it("embeds both tracked real-product screenshots in the README", () => {
    const readme = readFileSync(new URL("../README.md", import.meta.url), "utf8");
    expect(readme).toContain("![FlightMint desktop](docs/assets/desktop.png)");
    expect(readme).toContain("![FlightMint mobile](docs/assets/mobile.png)");
  });
});
