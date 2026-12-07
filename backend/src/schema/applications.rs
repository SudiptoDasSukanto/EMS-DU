pub const APPS_OF_EXAM: &str = "
SELECT id, exam_id, student_id, roll, applied_at, dept_status, hall_status, fee_status, paid_on, receipt
FROM applications WHERE exam_id = $1 ORDER BY roll";
pub const APP_BY_ID: &str = "
SELECT id, exam_id, student_id, roll, applied_at, dept_status, hall_status, fee_status, paid_on, receipt
FROM applications WHERE id = $1";
/// applications of students attached to a hall
pub const APPS_OF_HALL: &str = "
SELECT a.id, a.exam_id, a.student_id, a.roll, a.applied_at, a.dept_status, a.hall_status, a.fee_status, a.paid_on, a.receipt
FROM applications a JOIN students s ON s.id = a.student_id
WHERE s.hall_id = $1 ORDER BY a.exam_id, a.roll";

/// new application: next roll number = highest roll + 1 (10001 for the first one)
pub const INSERT_APP: &str = "
INSERT INTO applications (exam_id, student_id, roll, applied_at, dept_status, hall_status, fee_status)
VALUES ($1, $2, (SELECT COALESCE(MAX(roll), 10000) + 1 FROM applications), $3, 'Pending', 'Pending', 'Not_Required')
RETURNING id";
pub const SET_DEPT_DECISION: &str = "UPDATE applications SET dept_status = $2, fee_status = $3 WHERE id = $1";
pub const SET_HALL_STATUS: &str = "UPDATE applications SET hall_status = $2 WHERE id = $1";
pub const APPROVE_ALL_HALL_PENDING: &str = "
UPDATE applications a SET hall_status = 'Approved'
FROM students s
WHERE s.id = a.student_id AND a.exam_id = $1 AND s.hall_id = $2 AND a.hall_status = 'Pending'";
pub const SET_FEE_PAID: &str = "UPDATE applications SET fee_status = 'Paid', paid_on = $2, receipt = $3 WHERE id = $1";
