//! Request bodies (Deserialize) and the main computed response types (Serialize).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::exam_ctx::Head;

// ------------------------------------------------------------------ requests

#[derive(Debug, Deserialize)]
pub struct LoginReq {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct SwitchUserReq {
    pub user_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct NewOperationReq {
    pub exam_name: String,
    pub exam_year: i32,
    pub program: String,
    pub year_sem: String,
    pub session: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Deserialize)]
pub struct NewCourseReq {
    pub code: String,
    pub title: String,
    pub credit: f64,
    pub course_type: String,
}

#[derive(Debug, Deserialize)]
pub struct CourseTeacherReq {
    pub teacher_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct NewStudentReq {
    pub registration_no: String,
    pub name: String,
    pub hall_id: i64,
    pub attendance: i32,
    #[serde(default)]
    pub gender: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AttendanceReq {
    pub attendance: i32,
}

#[derive(Debug, Deserialize)]
pub struct PanelMemberReq {
    /// the member type (own dept / other dept / external) is derived from the teacher
    pub teacher_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct NewExternalReq {
    pub nid: String,
    pub name: String,
    pub designation: String,
    pub organization: String,
    #[serde(default)]
    pub mobile: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct NoteReq {
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct NewExamReq {
    pub operation_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct CommitteeMemberReq {
    pub teacher_id: i64,
    pub member_type: i16,
}

#[derive(Debug, Deserialize)]
pub struct StatusReq {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct AcDecisionReq {
    pub meeting: String,
    pub date: String,
    pub resolution: String,
    /// "approve" | "return"
    pub decision: String,
}

#[derive(Debug, Deserialize)]
pub struct NewSessionReq {
    pub year: i32,
    pub start_date: String,
    #[serde(default)]
    pub active: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RoutineRowReq {
    pub course_id: i64,
    pub date: String,
    pub time: String,
    pub duration: i32,
}

#[derive(Debug, Deserialize)]
pub struct ChairRoutineReq {
    pub rows: Vec<RoutineRowReq>,
    /// true = forward to ECO, false = save draft
    #[serde(default)]
    pub forward: bool,
}

#[derive(Debug, Deserialize)]
pub struct EcoRoutineReq {
    #[serde(default)]
    pub rows: Vec<RoutineRowReq>,
    #[serde(default)]
    pub venue: String,
    /// "approve" | "return"
    pub decision: String,
}

#[derive(Debug, Deserialize)]
pub struct FfWindowReq {
    pub ff_start: String,
    pub ff_close: String,
}

#[derive(Debug, Deserialize)]
pub struct FeeReq {
    pub date: String,
    pub receipt: String,
}

#[derive(Debug, Deserialize)]
pub struct MarkEntry {
    pub student_id: i64,
    pub head_index: i32,
    pub value: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct SaveMarksReq {
    /// "Teacher" | "Tabulator"
    pub provider: String,
    pub entries: Vec<MarkEntry>,
    #[serde(default)]
    pub r#final: bool,
}

#[derive(Debug, Deserialize)]
pub struct ScriptEntry {
    pub student_id: i64,
    pub value: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct SaveScriptsReq {
    pub entries: Vec<ScriptEntry>,
    #[serde(default)]
    pub r#final: bool,
}

#[derive(Debug, Deserialize)]
pub struct TeacherReq {
    pub teacher_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct InvigilatorReq {
    pub course_id: i64,
    pub teacher_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct ExaminerAssignment {
    pub course_id: i64,
    pub role: String,
    pub teacher_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ExaminersReq {
    pub assignments: Vec<ExaminerAssignment>,
}

#[derive(Debug, Deserialize)]
pub struct TemplateReq {
    pub heads: Vec<Head>,
}

#[derive(Debug, Deserialize)]
pub struct IeWindowReq {
    #[serde(default)]
    pub ie_start: String,
    #[serde(default)]
    pub ie_end: String,
    /// "open" | "close"
    pub action: String,
}

#[derive(Debug, Deserialize)]
pub struct PanelMembersQuery {
    pub department_id: Option<i64>,
    pub faculty_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ProviderQuery {
    pub provider: String,
}

#[derive(Debug, Deserialize)]
pub struct SheetQuery {
    /// "roll" | "attendance"
    pub kind: String,
}

// ----------------------------------------------------------------- responses

#[derive(Debug, Clone, Serialize)]
pub struct FlowStep {
    pub title: String,
    pub detail: String,
    pub who: String,
    /// "done" | "current" | "todo"
    pub state: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NameRef {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeptRef {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub faculty_id: i64,
}

/// One exam with its statuses, counts and position in the end-to-end flow.
/// Used by every list, dashboard and exam header in the UI.
#[derive(Debug, Clone, Serialize)]
pub struct ExamSummary {
    pub id: i64,
    pub operation_id: i64,
    pub title: String,
    pub department: DeptRef,
    pub exam_name: String,
    pub exam_year: i32,
    pub program: String,
    pub year_sem: String,
    pub session: String,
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
    pub ff_window_open: bool,
    pub venue: String,
    pub chairman: Option<NameRef>,
    pub routine_count: usize,
    pub applied_count: usize,
    pub eligible_count: usize,
    pub steps: Vec<FlowStep>,
    pub next_step: Option<FlowStep>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StudentRef {
    pub id: i64,
    pub registration_no: String,
    pub name: String,
    pub gender: String,
    pub hall_id: i64,
    pub hall_name: String,
    pub attendance: i32,
    pub department_code: String,
}

/// A form fill-up application with its computed flags.
#[derive(Debug, Clone, Serialize)]
pub struct ApplicationView {
    pub id: i64,
    pub exam_id: i64,
    pub roll: i32,
    pub applied_at: NaiveDate,
    pub student: StudentRef,
    pub dept_status: String,
    pub hall_status: String,
    pub fee_status: String,
    pub paid_on: Option<NaiveDate>,
    pub receipt: Option<String>,
    pub suggested: String,
    pub eligible: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CourseCell {
    pub total: Option<f64>,
    pub letter: Option<String>,
    pub gp: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TabRow {
    pub application_id: i64,
    pub student_id: i64,
    pub roll: i32,
    pub cells: Vec<CourseCell>,
    pub complete: bool,
    pub gpa: Option<String>,
}

// ---- official tabulation sheet

#[derive(Debug, Clone, Serialize)]
pub struct TsCourse {
    pub id: i64,
    pub code: String,
    pub title: String,
    pub credit: f64,
    pub full_marks: f64,
    /// shown as separate columns only when the course has more than one head
    pub heads: Vec<Head>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TsCell {
    pub has_template: bool,
    pub values: Vec<Option<f64>>,
    pub third: bool,
    pub total: Option<f64>,
    pub letter: Option<String>,
    pub gp: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TsRow {
    pub hall: String,
    pub registration_no: String,
    pub session: String,
    pub class_roll: usize,
    pub roll: i32,
    pub name: String,
    pub appeared: String,
    pub cells: Vec<TsCell>,
    pub total_credit: Option<f64>,
    pub total_gp: Option<f64>,
    pub gpa: Option<f64>,
    pub result: String,
    pub remarks: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct TsStat {
    pub enrolment: usize,
    pub present: usize,
    pub absent: usize,
    pub passed: usize,
    pub percentage: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct TsSigner {
    pub name: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TabSheet {
    pub heading: String,
    pub session: String,
    pub held_in: String,
    pub subject: String,
    pub year_sem: String,
    pub courses: Vec<TsCourse>,
    pub rows: Vec<TsRow>,
    pub any_third: bool,
    pub stats_male: TsStat,
    pub stats_female: TsStat,
    pub stats_total: TsStat,
    pub tabulators: Vec<String>,
    pub signers: Vec<TsSigner>,
    pub published_on: Option<NaiveDate>,
}
