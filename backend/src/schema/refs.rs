pub const FACULTIES: &str = "SELECT id, name, dean_teacher_id FROM faculties ORDER BY id";
pub const DEPARTMENTS: &str = "SELECT id, code, name, faculty_id, chairman_teacher_id FROM departments ORDER BY id";
pub const DEPARTMENT_BY_ID: &str = "SELECT id, code, name, faculty_id, chairman_teacher_id FROM departments WHERE id = $1";
pub const HALLS:&str = "SELECT id, name FROM halls ORDER BY id";
pub const TEACHERS: &str =
    "SELECT id, name, designation, department_id, organization, kind, nid, mobile, email FROM teachers ORDER BY id";

pub const INSERT_EXTERNAL_TEACHER: &str = "
INSERT INTO teachers (name, designation, department_id, organization, kind, nid, mobile, email)
VALUES ($1, $2, NULL, $3, 'External', $4, $5, $6)
RETURNING id";
