/// Removes all data (used before re-running the seed in demo mode).
pub const TRUNCATE_ALL: &str = "
TRUNCATE TABLE
    applications, mark_submissions, script_marks, marks, template_heads, tabulation_templates,
    topsheets, examiners, invigilators, routines, committee_members, exam_logs, exams,
    users, students, courses, academic_operations,
    panel_members, panel_departments, panel_faculty, panel_sessions,
    teachers, halls, departments, faculties
RESTART IDENTITY CASCADE";
