//! Everything about one exam, loaded in one go (see repository::exams::load_ctx).
//! The business rules that need many tables at once (flow tracker, eligibility,
//! script results, tabulation) work on this struct – see services::exam_ctx.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::entities::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Head {
    pub name: String,
    pub marks: f64,
    pub provider: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Template {
    pub course_id: i64,
    pub heads: Vec<Head>,
}

#[derive(Debug, Clone)]
pub struct ExamCtx {
    pub exam: Exam,
    pub op: Operation,
    pub dept: Department,
    pub courses: Vec<Course>,
    /// students enrolled in the academic operation (ordered by id = class roll order)
    pub students: Vec<Student>,
    /// form fill-up applications (ordered by roll)
    pub apps: Vec<Application>,
    pub committee: Vec<CommitteeMember>,
    pub routines: Vec<Routine>,
    pub invigilators: Vec<Invigilator>,
    pub examiners: Vec<Examiner>,
    pub topsheets: Vec<Topsheet>,
    pub templates: Vec<Template>,
    /// (course, student, head index) -> mark
    pub marks: HashMap<(i64, i64, i32), f64>,
    /// (topsheet, student) -> mark
    pub script_marks: HashMap<(i64, i64), f64>,
    /// (provider, course) with a final submission
    pub submissions: HashSet<(String, i64)>,
    pub logs: Vec<ExamLog>,
    /// the department has at least one Dean-approved examiner panel
    pub panel_ok: bool,
}
