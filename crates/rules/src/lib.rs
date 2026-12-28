//! Pure rules: dates, planner, counts, grades, matching.
//! No database, clock, network or files. The current time is passed in.
pub mod canvas {
    pub mod connection_state;
    pub mod course_text;
    pub mod expiry_reminder;
    pub mod judge_answer;
    pub mod suggest_courses;
    pub mod summarize_run;
    pub mod sync_timing;
}
pub mod ids;
pub mod show_time;
pub mod sources {
    pub mod compare_records;
    pub mod records;
}
