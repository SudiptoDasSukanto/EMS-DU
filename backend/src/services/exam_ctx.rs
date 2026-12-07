//! Rules that need the whole exam: eligibility, script results, the end-to-end
//! process tracker, tabulation and the official tabulation sheet.
//! Mirrors flowSteps / scriptResult / needsThird / tabulate / tabSheet of the prototype.

use chrono::NaiveDate;

use super::{
    refs::Refs,
    rules::{self, round1, ScriptResult},
};
use crate::{
    models::*,
    utils::{fmt_date, label, month_year},
};

/// JS `toFixed(2)` semantics (ties round up).
pub fn fixed2(x: f64) -> String {
    format!("{:.2}", (x * 100.0).round() / 100.0)
}

impl ExamCtx {
    pub fn title(&self) -> String {
        format!("{} {}", self.op.exam_name, self.op.exam_year)
    }
    pub fn course(&self, id: i64) -> Option<&Course> {
        self.courses.iter().find(|c| c.id == id)
    }
    pub fn written_courses(&self) -> Vec<&Course> {
        self.courses.iter().filter(|c| c.course_type == "Theory").collect()
    }
    pub fn student(&self, id: i64) -> Option<&Student> {
        self.students.iter().find(|s| s.id == id)
    }
    pub fn template_of(&self, course: i64) -> Option<&Template> {
        self.templates.iter().find(|t| t.course_id == course)
    }
    pub fn chair(&self) -> Option<i64> {
        self.committee.iter().find(|m| m.member_type == 1).map(|m| m.teacher_id)
    }
    pub fn committee_approved(&self) -> bool {
        self.exam.committee_status == "Approved"
    }
    pub fn is_member(&self, teacher: i64) -> bool {
        self.committee.iter().any(|m| m.teacher_id == teacher)
    }
    pub fn is_tabulator(&self, teacher: i64) -> bool {
        self.committee.iter().any(|m| m.member_type == 4 && m.teacher_id == teacher)
    }
    pub fn submitted(&self, provider: &str, course: i64) -> bool {
        self.submissions.contains(&(provider.to_string(), course))
    }
    /// eligible applications, ordered by roll
    pub fn eligible_apps(&self) -> Vec<&Application> {
        self.apps.iter().filter(|a| rules::is_eligible(a)).collect()
    }
    pub fn ff_window_open(&self, today: NaiveDate) -> bool {
        self.exam.ff_status == "Approved"
            && matches!((self.exam.ff_start, self.exam.ff_close), (Some(s), Some(c)) if s <= today && today <= c)
    }
    pub fn ie_window_open(&self, today: NaiveDate) -> bool {
        self.exam.ie_status == "Open"
            && matches!((self.exam.ie_start, self.exam.ie_end), (Some(s), Some(e)) if s <= today && today <= e)
    }
    pub fn topsheet(&self, course: i64, role: &str) -> Option<&Topsheet> {
        self.topsheets.iter().find(|t| t.course_id == course && t.role == role)
    }
    pub fn examiner(&self, course: i64, role: &str) -> Option<&Examiner> {
        self.examiners.iter().find(|x| x.course_id == course && x.role == role)
    }
    /// every written course has a first and a second examiner
    pub fn examiners_ok(&self) -> bool {
        let wc = self.written_courses();
        !wc.is_empty() && wc.iter().all(|c| self.examiner(c.id, "First").is_some() && self.examiner(c.id, "Second").is_some())
    }

    /// Final-exam mark of a student from the finalized top sheets.
    pub fn script_result(&self, course: i64, student: i64, max: f64) -> ScriptResult {
        let val = |role: &str| {
            self.topsheet(course, role)
                .filter(|t| t.status == "Finalized")
                .and_then(|t| self.script_marks.get(&(t.id, student)).copied())
        };
        rules::combine_scripts(val("First"), val("Second"), val("Third"), max)
    }

    /// Students whose first and second examiner marks differ by more than 20% (third examiner needed).
    pub fn needs_third(&self, course: i64) -> Vec<i64> {
        let max = match self.template_of(course).and_then(|t| t.heads.iter().find(|h| h.provider == "Script")) {
            Some(h) => h.marks,
            None => return vec![],
        };
        self.eligible_apps()
            .into_iter()
            .filter(|a| self.script_result(course, a.student_id, max).note == "third")
            .map(|a| a.student_id)
            .collect()
    }

    /// Mark of one head for one student (None = not available yet).
    pub fn head_mark(&self, course: i64, student: i64, idx: usize, head: &Head) -> Option<f64> {
        match head.provider.as_str() {
            "Attendance" => self.student(student).map(|s| rules::attendance_mark(s.attendance, head.marks)),
            "Script" => self.script_result(course, student, head.marks).mark,
            _ => self.marks.get(&(course, student, idx as i32)).copied(),
        }
    }

    pub fn committee_problems(&self) -> Vec<String> {
        let n = |t: i16| self.committee.iter().filter(|m| m.member_type == t).count();
        let mut p = vec![];
        if n(1) != 1 {
            p.push("exactly one Chairman".to_string());
        }
        if n(2) < 1 {
            p.push("at least one Member".into());
        }
        if n(3) < 1 {
            p.push("at least one External Member".into());
        }
        if n(4) < 1 {
            p.push("at least one Tabulator".into());
        }
        p
    }

    // ------------------------------------------------------------ tabulation

    /// Grades per course and GPA for every eligible student.
    pub fn tabulate(&self) -> (Vec<TabRow>, bool) {
        let rows: Vec<TabRow> = self
            .eligible_apps()
            .into_iter()
            .map(|a| {
                let (mut credits, mut points, mut complete) = (0.0, 0.0, true);
                let cells = self
                    .courses
                    .iter()
                    .map(|c| {
                        let empty = CourseCell { total: None, letter: None, gp: None };
                        let tpl = match self.template_of(c.id) {
                            Some(t) => t,
                            None => {
                                complete = false;
                                return empty;
                            }
                        };
                        let mut total = 0.0;
                        let mut missing = false;
                        for (i, h) in tpl.heads.iter().enumerate() {
                            match self.head_mark(c.id, a.student_id, i, h) {
                                Some(m) => total += m,
                                None => missing = true,
                            }
                        }
                        if missing {
                            complete = false;
                            return empty;
                        }
                        let max: f64 = tpl.heads.iter().map(|h| h.marks).sum();
                        let g = rules::grade(if max > 0.0 { total / max * 100.0 } else { 0.0 });
                        credits += c.credit;
                        points += g.gp * c.credit;
                        CourseCell { total: Some(round1(total)), letter: Some(g.letter.to_string()), gp: Some(g.gp) }
                    })
                    .collect();
                TabRow {
                    application_id: a.id,
                    student_id: a.student_id,
                    roll: a.roll,
                    cells,
                    complete,
                    gpa: if complete && credits > 0.0 { Some(fixed2(points / credits)) } else { None },
                }
            })
            .collect();
        let complete = !rows.is_empty() && rows.iter().all(|r| r.complete);
        (rows, complete)
    }

    /// Reasons the chairman cannot submit the tabulation yet.
    pub fn tabsheet_missing(&self) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        let mut push = |s: String| {
            if !out.contains(&s) {
                out.push(s)
            }
        };
        for c in &self.courses {
            let tpl = match self.template_of(c.id) {
                Some(t) => t,
                None => {
                    push(format!("{}: no template", c.code));
                    continue;
                }
            };
            for h in &tpl.heads {
                if h.provider == "Teacher" && !self.submitted("Teacher", c.id) {
                    push(format!("{}: in-course marks not submitted", c.code));
                }
                if h.provider == "Tabulator" && !self.submitted("Tabulator", c.id) {
                    push(format!("{}: tabulator marks not submitted", c.code));
                }
                if h.provider == "Script" && self.topsheets.iter().any(|t| t.course_id == c.id && t.status != "Finalized") {
                    push(format!("{}: scripts not finalized", c.code));
                }
            }
        }
        out
    }

    // ------------------------------------------------------------ process tracker

    pub fn flow_steps(&self, refs: &Refs) -> Vec<FlowStep> {
        let e = &self.exam;
        let committee_idx = match e.committee_status.as_str() {
            "Forwarded_to_Dean" => 1,
            "Dean_Approved" => 2,
            "AC_Approved" => 3,
            "Approved" => 4,
            _ => 0,
        };
        let elig = self.eligible_apps().len();
        let wc = self.written_courses();
        let assigned = !self.invigilators.is_empty()
            && self.committee.iter().any(|m| m.member_type == 4)
            && wc.iter().all(|c| self.examiner(c.id, "First").is_some() && self.examiner(c.id, "Second").is_some());
        let teacher_courses: Vec<&Course> = self
            .courses
            .iter()
            .filter(|c| self.template_of(c.id).map_or(false, |t| t.heads.iter().any(|h| h.provider == "Teacher")))
            .collect();
        let internal_done = !teacher_courses.is_empty() && teacher_courses.iter().all(|c| self.submitted("Teacher", c.id));
        let finalized = self.topsheets.iter().filter(|t| t.status == "Finalized").count();
        let scripts_done = !self.topsheets.is_empty()
            && finalized == self.topsheets.len()
            && wc.iter().all(|c| self.needs_third(c.id).is_empty());
        let chair = self.chair();

        let step = |t: &str, d: String, done: bool, who: &str| (t.to_string(), d, done, who.to_string());
        let raw = vec![
            step(
                "Academic operation set up",
                format!("{} courses, {} students", self.courses.len(), self.students.len()),
                !self.courses.is_empty() && !self.students.is_empty(),
                "Department Chairman",
            ),
            step("Examiner panel approved", "Department panel forwarded by the Dean".into(), self.panel_ok, "Department Chairman → Dean"),
            step("Exam created", self.title(), true, "Department Chairman"),
            step(
                "Exam committee formed & forwarded",
                format!("{} members", self.committee.len()),
                committee_idx >= 1,
                "Department Chairman",
            ),
            step("Dean recommendation", "Dean reviews and sends to Academic Committee".into(), committee_idx >= 2, "Dean"),
            step("Academic Committee approval", "Recorded by the Dean office".into(), committee_idx >= 3, "Dean (Academic Committee)"),
            step(
                "ECO approves committee",
                chair.map(|c| format!("Chairman: {}", refs.t_name(Some(c)))).unwrap_or_default(),
                committee_idx >= 4,
                "Exam Controller Office",
            ),
            step(
                "Exam routine",
                label(&e.routine_status).to_string(),
                e.routine_status == "Approved",
                if e.routine_status == "Approval_Pending" { "Exam Controller Office" } else { "Exam Committee Chairman" },
            ),
            step(
                "Form fill-up",
                format!("{} · {} applied · {} eligible", label(&e.ff_status), self.apps.len(), elig),
                e.ff_status == "Approved" && elig > 0,
                match e.ff_status.as_str() {
                    "Initiated" => "Exam Controller Office",
                    "Approved" => "Students → Department Chairman → Hall",
                    _ => "Exam Committee Chairman",
                },
            ),
            step("Invigilators, tabulators, examiners assigned", String::new(), assigned, "Exam Committee Chairman"),
            step("Tabulation template", label(&e.template_status).to_string(), e.template_status == "Completed", "Exam Committee Chairman"),
            step(
                "In-course marks submitted",
                if e.ie_status == "Open" {
                    format!("Window open until {}", fmt_date(e.ie_end))
                } else {
                    format!("Window {}", label(&e.ie_status))
                },
                internal_done,
                if e.ie_status == "Open" { "Course Teachers" } else { "Exam Committee Chairman" },
            ),
            step(
                "Final scripts evaluated",
                format!("{}/{} top sheets finalized", finalized, self.topsheets.len()),
                scripts_done,
                "Script Examiners",
            ),
            step(
                "Tabulation submitted",
                String::new(),
                matches!(e.result_status.as_str(), "Tabulated" | "Published"),
                "Tabulators → Exam Committee Chairman",
            ),
            step("Result published", String::new(), e.result_status == "Published", "Exam Controller Office"),
        ];
        let mut current_found = false;
        raw.into_iter()
            .map(|(title, detail, done, who)| {
                let state = if done {
                    "done"
                } else if current_found {
                    "todo"
                } else {
                    current_found = true;
                    "current"
                };
                FlowStep { title, detail, who, state: state.into() }
            })
            .collect()
    }

    pub fn summary(&self, refs: &Refs, today: NaiveDate) -> ExamSummary {
        let e = &self.exam;
        let steps = self.flow_steps(refs);
        let next_step = steps.iter().find(|s| s.state == "current").cloned();
        ExamSummary {
            id: e.id,
            operation_id: self.op.id,
            title: self.title(),
            department: DeptRef {
                id: self.dept.id,
                code: self.dept.code.clone(),
                name: self.dept.name.clone(),
                faculty_id: self.dept.faculty_id,
            },
            exam_name: self.op.exam_name.clone(),
            exam_year: self.op.exam_year,
            program: self.op.program.clone(),
            year_sem: self.op.year_sem.clone(),
            session: self.op.session.clone(),
            committee_status: e.committee_status.clone(),
            routine_status: e.routine_status.clone(),
            ff_status: e.ff_status.clone(),
            template_status: e.template_status.clone(),
            ie_status: e.ie_status.clone(),
            ie_start: e.ie_start,
            ie_end: e.ie_end,
            result_status: e.result_status.clone(),
            ff_start: e.ff_start,
            ff_close: e.ff_close,
            ff_window_open: self.ff_window_open(today),
            venue: e.venue.clone(),
            chairman: self.chair().map(|id| NameRef { id, name: refs.t_name(Some(id)) }),
            routine_count: self.routines.len(),
            applied_count: self.apps.len(),
            eligible_count: self.eligible_apps().len(),
            steps,
            next_step,
        }
    }

    pub fn app_view(&self, refs: &Refs, a: &Application) -> Option<ApplicationView> {
        let s = self.student(a.student_id)?;
        Some(ApplicationView {
            id: a.id,
            exam_id: a.exam_id,
            roll: a.roll,
            applied_at: a.applied_at,
            student: refs.student_ref(s, self.dept.id),
            dept_status: a.dept_status.clone(),
            hall_status: a.hall_status.clone(),
            fee_status: a.fee_status.clone(),
            paid_on: a.paid_on,
            receipt: a.receipt.clone(),
            suggested: rules::suggest_collegiate(s.attendance).to_string(),
            eligible: rules::is_eligible(a),
        })
    }

    /// Routine rows sorted by date: (routine, course)
    pub fn routine_sorted(&self) -> Vec<(&Routine, &Course)> {
        let mut v: Vec<(&Routine, &Course)> =
            self.routines.iter().filter_map(|r| self.course(r.course_id).map(|c| (r, c))).collect();
        v.sort_by_key(|(r, _)| r.exam_date);
        v
    }

    // ------------------------------------------------------------ official tabulation sheet

    fn course_detail(&self, c: &Course, student: i64) -> Option<TsCell> {
        let tpl = self.template_of(c.id)?;
        let (mut total, mut missing, mut third) = (0.0, false, false);
        let values = tpl
            .heads
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let m = if h.provider == "Script" {
                    let r = self.script_result(c.id, student, h.marks);
                    if r.note == "3rd" {
                        third = true;
                    }
                    r.mark
                } else {
                    self.head_mark(c.id, student, i, h)
                };
                match m {
                    Some(v) => total += v,
                    None => missing = true,
                }
                m
            })
            .collect();
        let max: f64 = tpl.heads.iter().map(|h| h.marks).sum();
        let total = total.round();
        let g = if missing { None } else { Some(rules::grade(if max > 0.0 { total / max * 100.0 } else { 0.0 })) };
        Some(TsCell {
            has_template: true,
            values,
            third,
            total: if missing { None } else { Some(total) },
            letter: g.as_ref().map(|g| g.letter.to_string()),
            gp: g.map(|g| g.gp),
        })
    }

    pub fn tab_sheet(&self, refs: &Refs) -> TabSheet {
        let o = &self.op;
        let held_in = self.routines.iter().map(|r| r.exam_date).min().map(month_year).unwrap_or_else(|| "—".into());
        let rest: String = o.exam_name.replacen(&o.year_sem, "", 1).split_whitespace().collect::<Vec<_>>().join(" ");
        let heading = format!("Tabulation Sheet for {} {} - {}", o.year_sem, rest, o.exam_year);

        let mut male = TsStat::default();
        let mut female = TsStat::default();
        let mut any_third = false;
        let codes = self.courses.iter().map(|c| c.code.clone()).collect::<Vec<_>>().join(", ");
        let eligible = self.eligible_apps();

        let mut rows = vec![];
        for a in &eligible {
            let s = match self.student(a.student_id) {
                Some(s) => s,
                None => continue,
            };
            let (mut credits, mut tgp, mut complete) = (0.0, 0.0, true);
            let mut fails: Vec<String> = vec![];
            let cells: Vec<TsCell> = self
                .courses
                .iter()
                .map(|c| match self.course_detail(c, a.student_id) {
                    None => {
                        complete = false;
                        TsCell { has_template: false, values: vec![], third: false, total: None, letter: None, gp: None }
                    }
                    Some(d) => {
                        match (&d.total, &d.letter, d.gp) {
                            (Some(_), Some(l), Some(gp)) => {
                                credits += c.credit;
                                tgp += gp * c.credit;
                                if l == "F" {
                                    fails.push(c.code.clone());
                                }
                            }
                            _ => complete = false,
                        }
                        if d.third {
                            any_third = true;
                        }
                        d
                    }
                })
                .collect();
            let st = if s.gender == "F" { &mut female } else { &mut male };
            st.enrolment += 1;
            st.present += 1;
            if complete && fails.is_empty() {
                st.passed += 1;
            }
            let mut remarks = vec![];
            if !fails.is_empty() {
                remarks.push(format!("F in {}", fails.join(", ")));
            }
            if a.dept_status != "Collegiate" {
                remarks.push(label(&a.dept_status).to_string());
            }
            rows.push(TsRow {
                hall: refs.hall_name(s.hall_id),
                registration_no: s.registration_no.clone(),
                session: o.session.clone(),
                class_roll: self.students.iter().position(|x| x.id == s.id).map(|i| i + 1).unwrap_or(0),
                roll: a.roll,
                name: s.name.clone(),
                appeared: codes.clone(),
                cells,
                total_credit: if complete { Some(credits) } else { None },
                total_gp: if complete { Some(tgp) } else { None },
                gpa: if complete && credits > 0.0 { Some(tgp / credits) } else { None },
                result: if !complete {
                    "Incomplete".into()
                } else if !fails.is_empty() {
                    "Failed".into()
                } else {
                    "Passed".into()
                },
                remarks: remarks.join("; "),
            });
        }
        // enrolled students without an eligible form fill-up: registered but absent
        for s in &self.students {
            if !eligible.iter().any(|a| a.student_id == s.id) {
                if s.gender == "F" { &mut female } else { &mut male }.enrolment += 1;
            }
        }
        let finish = |mut x: TsStat| {
            x.absent = x.enrolment - x.present;
            x.percentage = if x.present > 0 { ((x.passed as f64 / x.present as f64) * 100.0).round() as usize } else { 0 };
            x
        };
        let total = TsStat {
            enrolment: male.enrolment + female.enrolment,
            present: male.present + female.present,
            passed: male.passed + female.passed,
            ..Default::default()
        };

        let courses = self
            .courses
            .iter()
            .map(|c| {
                let t = self.template_of(c.id);
                TsCourse {
                    id: c.id,
                    code: c.code.clone(),
                    title: c.title.clone(),
                    credit: c.credit,
                    full_marks: t.map(|t| t.heads.iter().map(|h| h.marks).sum()).unwrap_or(100.0),
                    heads: t.filter(|t| t.heads.len() > 1).map(|t| t.heads.clone()).unwrap_or_default(),
                }
            })
            .collect();

        let mut signers = vec![];
        for m in self.committee.iter().filter(|m| m.member_type == 1) {
            signers.push(TsSigner { name: refs.t_name(Some(m.teacher_id)), role: "Chairman".into() });
        }
        for m in self.committee.iter().filter(|m| m.member_type == 2 || m.member_type == 3) {
            signers.push(TsSigner {
                name: refs.t_name(Some(m.teacher_id)),
                role: if m.member_type == 3 { "Member (External)".into() } else { "Member".into() },
            });
        }

        TabSheet {
            heading,
            session: o.session.clone(),
            held_in,
            subject: self.dept.name.clone(),
            year_sem: o.year_sem.clone(),
            courses,
            rows,
            any_third,
            stats_male: finish(male),
            stats_female: finish(female),
            stats_total: finish(total),
            tabulators: self.committee.iter().filter(|m| m.member_type == 4).map(|m| refs.t_name(Some(m.teacher_id))).collect(),
            signers,
            published_on: if self.exam.result_status == "Published" {
                self.logs.iter().rev().find(|l| l.action.to_lowercase().contains("published")).map(|l| l.at)
            } else {
                None
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixed2;

    #[test]
    fn fixed2_rounds_half_up_like_js() {
        assert_eq!(fixed2(3.125), "3.13");
        assert_eq!(fixed2(2.0), "2.00");
        assert_eq!(fixed2(3.4166666), "3.42");
    }
}
