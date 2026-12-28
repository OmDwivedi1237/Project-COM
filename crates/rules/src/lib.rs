//! Pure rules: dates, planner, counts, grades, matching.
//! No database, clock, network or files. The current time is passed in.
pub mod canvas {
    pub mod course_text;
    pub mod judge_answer;
    pub mod suggest_courses;
}
pub mod ids;
pub mod sources {
    pub mod compare_records;
    pub mod records;
}
