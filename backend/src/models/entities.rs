//! Row structs – one per table (column names = field names).

use chrono::NaiveDate;
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CurrentUser {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub role: String,
    pub department_id: Option<i64>,
    pub faculty_id: Option<i64>,
    pub hall_id: Option<i64>,
    pub teacher_id: Option<i64>,
    pub student_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct UserListItem {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub role: String,
    pub is_committee_chair: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Faculty {
    pub id: i64,
    pub name: String,
    pub dean_teacher_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Department {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub faculty_id: i64,
    pub chairman_teacher_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Hall {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Teacher {
    pub id: i64,
    pub name: String,
    pub designation: String,
    pub department_id: Option<i64>,
    pub organization: String,
    pub kind: String,
    pub nid: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PanelSession {
    pub id: i64,
    pub year: i32,
    pub start_date: NaiveDate,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PanelFaculty {
    pub id: i64,
    pub session_id: i64,
    pub faculty_id: i64,
    pub dean_status: String,
    pub eco_status: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PanelDepartment {
    pub id: i64,
    pub session_id: i64,
    pub department_id: i64,
    pub status: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PanelMember {
    pub id: i64,
    pub session_id: i64,
    pub department_id: i64,
    pub teacher_id: i64,
    pub member_type: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Operation {
    pub id: i64,
    pub department_id: i64,
    pub exam_name: String,
    pub exam_year: i32,
    pub program: String,
    pub year_sem: String,
    pub session: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Course {
    pub id: i64,
    pub operation_id: i64,
    pub code: String,
    pub title: String,
    pub credit: f64,
    pub course_type: String,
    pub teacher_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Student {
    pub id: i64,
    pub operation_id: i64,
    pub registration_no: String,
    pub name: String,
    pub gender: String,
    pub hall_id: i64,
    pub attendance: i32,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Exam {
    pub id: i64,
    pub operation_id: i64,
    pub committee_status: String,
    pub routine_status: String,
    pub ff_status: String,
    pub template_status: String,
    pub ie_status: String,
    pub ie_start: Option<NaiveDate>,
    pub ie_end: Option<NaiveDate>,
    pub result_status: String,
    pub ff_start: Option<NaiveDate>,
    pub ff_close: Option<NaiveDate>,
    pub venue: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct ExamLog {
    pub id: i64,
    pub exam_id: i64,
    pub at: NaiveDate,
    pub by_name: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CommitteeMember {
    pub id: i64,
    pub exam_id: i64,
    pub teacher_id: i64,
    pub member_type: i16,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Routine {
    pub id: i64,
    pub exam_id: i64,
    pub course_id: i64,
    pub exam_date: NaiveDate,
    /// "HH:MM"
    pub start_time: String,
    pub duration_hours: i32,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Invigilator {
    pub id: i64,
    pub exam_id: i64,
    pub course_id: i64,
    pub teacher_id: i64,
    pub is_chief: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Examiner {
    pub id: i64,
    pub exam_id: i64,
    pub course_id: i64,
    pub role: String,
    pub teacher_id: i64,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Topsheet {
    pub id: i64,
    pub exam_id: i64,
    pub course_id: i64,
    pub role: String,
    pub teacher_id: i64,
    pub status: String,
    pub handed_on: Option<NaiveDate>,
    pub finalized_on: Option<NaiveDate>,
}

/// template_heads joined with its template (exam/course).
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct TemplateHeadRow {
    pub course_id: i64,
    pub position: i32,
    pub name: String,
    pub marks: f64,
    pub provider: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct MarkRow {
    pub course_id: i64,
    pub student_id: i64,
    pub head_index: i32,
    pub value: f64,
}

#[derive(Debug, Clone, FromRow)]
pub struct ScriptMarkRow {
    pub topsheet_id: i64,
    pub student_id: i64,
    pub value: f64,
}

#[derive(Debug, Clone, FromRow)]
pub struct SubmissionRow {
    pub course_id: i64,
    pub provider: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Application {
    pub id: i64,
    pub exam_id: i64,
    pub student_id: i64,
    pub roll: i32,
    pub applied_at: NaiveDate,
    pub dept_status: String,
    pub hall_status: String,
    pub fee_status: String,
    pub paid_on: Option<NaiveDate>,
    pub receipt: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct CountRow {
    pub key1: i64,
    pub key2: i64,
    pub n: i64,
}
