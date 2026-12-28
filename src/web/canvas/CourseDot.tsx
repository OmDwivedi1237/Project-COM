/** The engine counts them from 1. */
const COLORS = ["coral", "blue", "yellow", "violet", "green", "pink", "ice", "lime"];

/** Always beside the name of the course. */
export const CourseDot = ({ color }: { color: number }) => <i className="dot" data-course={COLORS[color - 1]} />;
