import { expect, test } from "@playwright/test";
import { showDate, showMoment } from "../../src/web/core/show-time.ts";

const SCHOOL = "America/New_York";

for (const [name, at, shown] of [
  ["11:59 pm is still that evening", "2026-10-06T03:59:00Z", "Mon Oct 5, 11:59 pm"],
  ["midnight belongs to the evening that it ends", "2026-10-06T04:00:00Z", "Mon Oct 5, 12:00 am (midnight tonight)"],
  [
    "a part of a second later it is still midnight",
    "2026-10-06T04:00:00.500Z",
    "Mon Oct 5, 12:00 am (midnight tonight)",
  ],
  ["a second later it is the next day", "2026-10-06T04:00:01Z", "Tue Oct 6, 12:00 am"],
  ["the hour before the clocks go forward", "2026-03-08T06:59:00Z", "Sun Mar 8, 1:59 am"],
  ["the hour that is left out", "2026-03-08T07:00:00Z", "Sun Mar 8, 3:00 am"],
  ["the hour that comes twice, first", "2026-11-01T05:30:00Z", "Sun Nov 1, 1:30 am"],
  ["the hour that comes twice, second", "2026-11-01T06:30:00Z", "Sun Nov 1, 1:30 am"],
  ["midnight after a day of 25 hours", "2026-11-02T05:00:00Z", "Sun Nov 1, 12:00 am (midnight tonight)"],
  ["the last minute with am", "2026-10-06T11:59:00Z", "Tue Oct 6, 7:59 am"],
  ["from 8:00 in the morning without am", "2026-10-06T12:00:00Z", "Tue Oct 6, 8:00"],
  ["noon", "2026-10-06T16:00:00Z", "Tue Oct 6, 12:00"],
  ["until 7:59 in the evening without pm", "2026-10-06T23:59:00Z", "Tue Oct 6, 7:59"],
  ["from 8:00 in the evening with pm", "2026-10-07T00:00:00Z", "Tue Oct 6, 8:00 pm"],
] as const) {
  test(`shows the time of the school: ${name}`, () => {
    expect(showMoment(at, SCHOOL)).toBe(shown);
  });
}

test("a day of another year is shown with its year", () => {
  const now = new Date(2026, 11, 28);
  expect(showDate("2026-12-31", now)).toBe("Thu Dec 31");
  expect(showDate("2027-01-01", now)).toBe("Fri Jan 1, 2027");
});

test("a PC in another time zone shows the same", () => {
  const before = process.env.TZ;
  process.env.TZ = "Asia/Tokyo";
  expect(new Date("2026-10-06T04:00:00Z").getHours()).toBe(13); // the PC really is in Tokyo now
  expect(showMoment("2026-10-06T04:00:00Z", SCHOOL)).toBe("Mon Oct 5, 12:00 am (midnight tonight)");
  expect(showMoment("2026-10-06T04:00:00Z", "Asia/Tokyo")).toBe("Tue Oct 6, 1:00");
  if (before === undefined) delete process.env.TZ;
  else process.env.TZ = before;
});
