// ---- exams
pub const EXAM_BY_ID: &str = "
SELECT id, operation_id, committee_status, routine_status, ff_status, template_status, ie_status,
       ie_start, ie_end, result_status, ff_start, ff_close, venue
FROM exams WHERE id = $1";
pub const EXAM_IDS_ALL: &str = "SELECT id FROM exams ORDER BY id";
pub const EXAM_IDS_OF_DEPARTMENT: &str = "
SELECT e.id FROM exams e JOIN academic_operations o ON o.id = e.operation_id
WHERE o.department_id = $1 ORDER BY e.id";
pub const EXAM_IDS_OF_FACULTY: &str = "
SELECT e.id FROM exams e
JOIN academic_operations o ON o.id = e.operation_id
JOIN departments d ON d.id = o.department_id
WHERE d.faculty_id = $1 ORDER BY e.id";
pub const EXAM_ID_OF_OPERATION: &str = "SELECT id FROM exams WHERE operation_id = $1";
pub const EXAM_IDS_WITH_APPLICATIONS: &str = "SELECT DISTINCT exam_id FROM applications ORDER BY exam_id";
/// approved committees chaired by a teacher
pub const CHAIR_EXAM_IDS: &str = "
SELECT e.id FROM exams e JOIN committee_members cm ON cm.exam_id = e.id
WHERE e.committee_status = 'Approved' AND cm.member_type = 1 AND cm.teacher_id = $1 ORDER BY e.id";
/// approved committees where a teacher is a tabulator
pub const TABULATOR_EXAM_IDS: &str = "
SELECT e.id FROM exams e JOIN committee_members cm ON cm.exam_id = e.id
WHERE e.committee_status = 'Approved' AND cm.member_type = 4 AND cm.teacher_id = $1 ORDER BY e.id";

pub const INSERT_EXAM: &str = "INSERT INTO exams (operation_id) VALUES ($1) RETURNING id";
pub const SET_COMMITTEE_STATUS: &str = "UPDATE exams SET committee_status = $2 WHERE id = $1";
pub const SET_ROUTINE_STATUS: &str = "UPDATE exams SET routine_status = $2 WHERE id = $1";
pub const APPROVE_ROUTINE: &str = "UPDATE exams SET routine_status = 'Approved', venue = $2 WHERE id = $1";
pub const SET_FF_STATUS: &str = "UPDATE exams SET ff_status = $2 WHERE id = $1";
pub const SET_FF_WINDOW: &str = "UPDATE exams SET ff_status = 'Approved', ff_start = $2, ff_close = $3 WHERE id = $1";
pub const SET_TEMPLATE_STATUS: &str = "UPDATE exams SET template_status = $2 WHERE id = $1";
pub const OPEN_IE_WINDOW: &str = "UPDATE exams SET ie_status = 'Open', ie_start = $2, ie_end = $3 WHERE id = $1";
pub const CLOSE_IE_WINDOW: &str = "UPDATE exams SET ie_status = 'Closed' WHERE id = $1";
pub const SET_RESULT_STATUS: &str = "UPDATE exams SET result_status = $2 WHERE id = $1";

// ---- activity log
pub const LOGS_OF_EXAM: &str = "SELECT id, exam_id, at, by_name, action FROM exam_logs WHERE exam_id = $1 ORDER BY id";
pub const INSERT_LOG: &str = "INSERT INTO exam_logs (exam_id, at, by_name, action) VALUES ($1, $2, $3, $4)";

// ---- committee
pub const COMMITTEE_OF_EXAM: &str = "SELECT id, exam_id, teacher_id, member_type FROM committee_members WHERE exam_id = $1 ORDER BY id";
pub const COMMITTEE_MEMBER_BY_ID: &str = "SELECT id, exam_id, teacher_id, member_type FROM committee_members WHERE id = $1";
pub const INSERT_COMMITTEE_MEMBER: &str =
    "INSERT INTO committee_members (exam_id, teacher_id, member_type) VALUES ($1, $2, $3) RETURNING id";
pub const DELETE_COMMITTEE_MEMBER: &str = "DELETE FROM committee_members WHERE id = $1";

// ---- routine
pub const ROUTINES_OF_EXAM: &str = "
SELECT id, exam_id, course_id, exam_date, to_char(start_time, 'HH24:MI') AS start_time, duration_hours
FROM routines WHERE exam_id = $1 ORDER BY id";
pub const DELETE_ROUTINES_OF_EXAM: &str = "DELETE FROM routines WHERE exam_id = $1";
pub const INSERT_ROUTINE: &str =
    "INSERT INTO routines (exam_id, course_id, exam_date, start_time, duration_hours) VALUES ($1, $2, $3, $4::time, $5)";
pub const UPDATE_ROUTINE: &str =
    "UPDATE routines SET exam_date = $3, start_time = $4::time, duration_hours = $5 WHERE exam_id = $1 AND course_id = $2";

// ---- invigilators
pub const INVIGILATORS_OF_EXAM: &str =
    "SELECT id, exam_id, course_id, teacher_id, is_chief FROM invigilators WHERE exam_id = $1 ORDER BY id";
pub const INVIGILATORS_OF_TEACHER: &str =
    "SELECT id, exam_id, course_id, teacher_id, is_chief FROM invigilators WHERE teacher_id = $1 ORDER BY id";
pub const INSERT_INVIGILATOR: &str =
    "INSERT INTO invigilators (exam_id, course_id, teacher_id, is_chief) VALUES ($1, $2, $3, $4)";
pub const DELETE_INVIGILATOR: &str = "DELETE FROM invigilators WHERE id = $1";
pub const SET_CHIEF_ONLY: &str = "UPDATE invigilators SET is_chief = (id = $3) WHERE exam_id = $1 AND course_id = $2";

// ---- examiners & top sheets
pub const EXAMINERS_OF_EXAM: &str =
    "SELECT id, exam_id, course_id, role, teacher_id FROM examiners WHERE exam_id = $1 ORDER BY id";
pub const DELETE_EXAMINER_SLOT: &str = "DELETE FROM examiners WHERE exam_id = $1 AND course_id = $2 AND role = $3";
pub const INSERT_EXAMINER: &str = "INSERT INTO examiners (exam_id, course_id, role, teacher_id) VALUES ($1, $2, $3, $4)";

pub const TOPSHEETS_OF_EXAM: &str = "
SELECT id, exam_id, course_id, role, teacher_id, status, handed_on, finalized_on
FROM topsheets WHERE exam_id = $1 ORDER BY id";
pub const TOPSHEETS_OF_TEACHER: &str = "
SELECT id, exam_id, course_id, role, teacher_id, status, handed_on, finalized_on
FROM topsheets WHERE teacher_id = $1 ORDER BY id";
pub const TOPSHEET_BY_ID: &str = "
SELECT id, exam_id, course_id, role, teacher_id, status, handed_on, finalized_on
FROM topsheets WHERE id = $1";
pub const DELETE_TOPSHEET_SLOT: &str = "DELETE FROM topsheets WHERE exam_id = $1 AND course_id = $2 AND role = $3";
pub const INSERT_TOPSHEET: &str =
    "INSERT INTO topsheets (exam_id, course_id, role, teacher_id, status) VALUES ($1, $2, $3, $4, 'New')";
pub const HAND_OVER_TOPSHEET: &str = "UPDATE topsheets SET status = 'HandedOver', handed_on = $2 WHERE id = $1";
pub const SET_TOPSHEET_STATUS: &str = "UPDATE topsheets SET status = $2, finalized_on = $3 WHERE id = $1";

// ---- tabulation templates
pub const TEMPLATE_HEADS_OF_EXAM: &str = "
SELECT t.course_id, h.position, h.name, h.marks, h.provider
FROM tabulation_templates t JOIN template_heads h ON h.template_id = t.id
WHERE t.exam_id = $1 ORDER BY t.course_id, h.position";
pub const UPSERT_TEMPLATE: &str = "
INSERT INTO tabulation_templates (exam_id, course_id) VALUES ($1, $2)
ON CONFLICT (exam_id, course_id) DO UPDATE SET exam_id = EXCLUDED.exam_id
RETURNING id";
pub const DELETE_TEMPLATE_HEADS: &str = "DELETE FROM template_heads WHERE template_id = $1";
pub const INSERT_TEMPLATE_HEAD: &str =
    "INSERT INTO template_heads (template_id, position, name, marks, provider) VALUES ($1, $2, $3, $4, $5)";

// ---- marks
pub const MARKS_OF_EXAM: &str = "SELECT course_id, student_id, head_index, value FROM marks WHERE exam_id = $1";
pub const UPSERT_MARK: &str = "
INSERT INTO marks (exam_id, course_id, student_id, head_index, value) VALUES ($1, $2, $3, $4, $5)
ON CONFLICT (exam_id, course_id, student_id, head_index) DO UPDATE SET value = EXCLUDED.value";
pub const DELETE_MARK: &str =
    "DELETE FROM marks WHERE exam_id = $1 AND course_id = $2 AND student_id = $3 AND head_index = $4";

pub const SCRIPT_MARKS_OF_EXAM: &str = "
SELECT sm.topsheet_id, sm.student_id, sm.value
FROM script_marks sm JOIN topsheets t ON t.id = sm.topsheet_id WHERE t.exam_id = $1";
pub const UPSERT_SCRIPT_MARK: &str = "
INSERT INTO script_marks (topsheet_id, student_id, value) VALUES ($1, $2, $3)
ON CONFLICT (topsheet_id, student_id) DO UPDATE SET value = EXCLUDED.value";
pub const DELETE_SCRIPT_MARK: &str = "DELETE FROM script_marks WHERE topsheet_id = $1 AND student_id = $2";

pub const SUBMISSIONS_OF_EXAM: &str = "SELECT course_id, provider FROM mark_submissions WHERE exam_id = $1";
pub const INSERT_SUBMISSION: &str =
    "INSERT INTO mark_submissions (exam_id, course_id, provider) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING";
