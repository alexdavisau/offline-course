// The on-phone checker against the server's: every case of the parity
// fixture (written by `UPDATE_PARITY=1 cargo test --test offline_parity`)
// must come out the same. A mismatch is a bug in web/offline/check.js.
// The fixture is grouped by lesson: [{module, lesson, spec, cases: [{given,
// outcome}]}].
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { checkOffline } from "../../web/offline/check.js";

const fixture = JSON.parse(
  readFileSync(new URL("./fixtures/offline_parity.json", import.meta.url), "utf8"),
);

test("every_fixture_case_matches_rust", () => {
  assert.ok(fixture.length > 100, `only ${fixture.length} lessons`);
  const wrong = [];
  let cases = 0;
  for (const { module, lesson, spec, cases: each } of fixture) {
    for (const { given, outcome } of each) {
      cases++;
      const got = checkOffline(spec, given);
      try {
        assert.deepStrictEqual(got, outcome);
      } catch {
        wrong.push({ module, lesson, given, got, want: outcome });
      }
    }
  }
  assert.ok(cases > 1000, `only ${cases} cases`);
  for (const group of ["_regex_subset", "_text_rules", "_criteria"]) {
    assert.ok(
      fixture.some((l) => l.module === group && l.cases.length > 0),
      `no ${group} cases`,
    );
  }
  assert.deepStrictEqual(wrong.slice(0, 5), [], `${wrong.length} of ${cases} cases differ`);
});

test("regex_leading_i_flag", () => {
  const spec = { type: "answer", expected: "(?i)yes", match: "regex", hint: null };
  assert.equal(checkOffline(spec, "YES").passed, true);
  assert.equal(checkOffline(spec, "Yes.").passed, true);
  assert.equal(checkOffline(spec, "no").passed, false);
});
