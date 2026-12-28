/** "Tue Oct 6, 3:30" in the given time zone, by the Plain Time Rule of DESIGN.md: from 8:00 to 7:59 without am or pm. */
export function showMoment(at: string | Date, timeZone: string): string {
  const moment = new Date(at);
  const { hour, minute, second } = readParts(moment, timeZone);
  const isMidnight = Number(hour) + Number(minute) + Number(second) === 0;
  if (isMidnight) {
    // "Tuesday at midnight" is read as the next evening. So it gets the date of the evening that it ends.
    return `${showDay(new Date(moment.getTime() - 1000), timeZone)}, 12:00 am (midnight tonight)`;
  }
  const isDaytime = Number(hour) >= 8 && Number(hour) < 20;
  const half = isDaytime ? "" : Number(hour) < 12 ? " am" : " pm";
  return `${showDay(moment, timeZone)}, ${Number(hour) % 12 || 12}:${minute}${half}`;
}

/** By the clock of this device, for what is about this device and not about the school. */
export const showLocalMoment = (at: string | Date): string =>
  showMoment(at, Intl.DateTimeFormat().resolvedOptions().timeZone);

/** "Tue Oct 20" for a day without a time, such as `2026-10-20`. In another year than now with the year. */
export function showDate(day: string, now = new Date()): string {
  const year = day.slice(0, 4);
  return showDay(new Date(day), "UTC") + (year === String(now.getFullYear()) ? "" : `, ${year}`);
}

function showDay(moment: Date, timeZone: string): string {
  const { weekday, month, day } = readParts(moment, timeZone);
  return `${weekday} ${month} ${day}`;
}

function readParts(moment: Date, timeZone: string): Partial<Record<Intl.DateTimeFormatPartTypes, string>> {
  const format = new Intl.DateTimeFormat("en-US", {
    timeZone,
    weekday: "short",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    hourCycle: "h23",
  });
  return Object.fromEntries(format.formatToParts(moment).map((part) => [part.type, part.value]));
}
