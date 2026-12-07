// ---- academic operations
pub const OPS_OF_DEPARTMENT: &str = "
SELECT id, department_id, exam_name, exam_year, program, year_sem, session, start_date, end_date
FROM academic_operations WHERE department_id = $1 ORDER BY id";
pub const OP_BY_ID: &str = "
SELECT id, department_id, exam_name, exam_year, program, year_sem, session, start_date, end_date
FROM academic_operations WHERE id = $1";
pub const INSERT_OP: &str = "
INSERT INTO academic_operations (department_id, exam_name, exam_year, program, year_sem, session, start_date, end_date)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id";
/// (operation id, course count, student count)
pub const OP_COUNTS: &str = "
SELECT o.id AS key1,
       (SELECT COUNT(*) FROM courses c WHERE c.operation_id = o.id) AS key2,
       (SELECT COUNT(*) FROM students s WHERE s.operation_id = o.id) AS n
FROM academic_operations o WHERE o.department_id = $1";

// ---- courses
pub const COURSES_OF_OP: &str =
    "SELECT id, operation_id, code, title, credit, course_type, teacher_id FROM courses WHERE operation_id = $1 ORDER BY id";
pub const COURSE_BY_ID: &str =
    "SELECT id, operation_id, code, title, credit, course_type, teacher_id FROM courses WHERE id = $1";
pub const COURSES_OF_TEACHER_WITH_EXAM: &str = "
SELECT c.id, c.operation_id, c.code, c.title, c.credit, c.course_type, c.teacher_id
FROM courses c JOIN exams e ON e.operation_id = c.operation_id
WHERE c.teacher_id = $1 ORDER BY c.id";
pub const INSERT_COURSE: &str = "
INSERT INTO courses (operation_id, code, title, credit, course_type, teacher_id)
VALUES ($1, $2, $3, $4, $5, NULL) RETURNING id";
pub const SET_COURSE_TEACHER: &str = "UPDATE courses SET teacher_id = $2 WHERE id = $1";
pub const DELETE_COURSE: &str = "DELETE FROM courses WHERE id = $1";

// ---- students
pub const STUDENTS_OF_OP: &str =
    "SELECT id, operation_id, registration_no, name, gender, hall_id, attendance FROM students WHERE operation_id = $1 ORDER BY id";
pub const STUDENT_BY_ID: &str =
    "SELECT id, operation_id, registration_no, name, gender, hall_id, attendance FROM students WHERE id = $1";
pub const INSERT_STUDENT: &str = "
INSERT INTO students (operation_id, registration_no, name, gender, hall_id, attendance)
VALUES ($1, $2, $3, $4, $5, $6) RETURNING id";
pub const SET_ATTENDANCE: &str = "UPDATE students SET attendance = $2 WHERE id = $1";
pub const DELETE_STUDENT: &str = "DELETE FROM students WHERE id = $1";
