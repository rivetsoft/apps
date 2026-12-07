// Writes the drawn Rivets here from the website's src/rivets/art.ts, in its softInk look:
// node --experimental-strip-types export.mjs PATH/TO/rivetsoft.github.io/src/rivets/art.ts .
import { pathToFileURL } from "node:url";
import { writeFileSync, mkdirSync } from "node:fs";
const [art, out] = process.argv.slice(2);
const { rivetSvg } = await import(pathToFileURL(art).href);
const fixed = { ink: "#24121b", eye: "#fffafc", paper: "#fffafc", "prop-light": "#b09aa2", check: "#1f9e70", spark: "#fff270",
  // The ones a Rivet's color or the theme changes, as stand-ins the tint replaces.
  fill: "#f7f2f4", shade: "#d3c2cb", blush: "#e07aab", hard: "#010101", mark: "#020202", prop: "#3b2731", "prop-accent": "#0084b9", screen: "#0084b8" };
mkdirSync(out, { recursive: true });
for (const pose of ["face", "hello", "wave", "typing", "reading", "todo", "asleep", "thinking", "cheer"]) {
  let svg = rivetSvg({ pose, color: "white", label: "Rivet" });
  svg = svg.replace(/var\(--rv-([a-z-]+)\)/g, (_, n) => { if (!(n in fixed)) throw new Error(n); return fixed[n]; });
  // The site's head crop cuts off the cap's outline and hard shadow at the right; this one holds
  // all of it, centered.
  if (pose === "face") svg = svg.replace('viewBox="20 22 160 160"', 'viewBox="16 17 173 173"');
  svg = svg.replace(/ class="[^"]*"/g, "").replace(/ role="img" aria-label="Rivet"/, "").replace(/ focusable="false"/, "");
  writeFileSync(out + "/" + pose + ".svg", svg + "\n");
}
