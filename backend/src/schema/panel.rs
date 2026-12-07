// ---- sessions
pub const SESSIONS: &str = "SELECT id, year, start_date, active FROM panel_sessions ORDER BY year DESC";
pub const SESSION_BY_ID: &str = "SELECT id, year, start_date, active FROM panel_sessions WHERE id = $1";
pub const SESSION_YEAR_EXISTS: &str = "SELECT EXISTS (SELECT 1 FROM panel_sessions WHERE year = $1)";
pub const DEACTIVATE_ALL_SESSIONS: &str = "UPDATE panel_sessions SET active = FALSE";
pub const INSERT_SESSION: &str = "INSERT INTO panel_sessions (year, start_date, active) VALUES ($1, $2, $3) RETURNING id";
/// status rows for every faculty and department are created with the session
pub const INSERT_FACULTY_ROWS: &str = "INSERT INTO panel_faculty (session_id, faculty_id) SELECT $1, id FROM faculties ORDER BY id";
pub const INSERT_DEPARTMENT_ROWS: &str =
    "INSERT INTO panel_departments (session_id, department_id) SELECT $1, id FROM departments ORDER BY id";

// ---- faculty rows (Dean → ECO)
pub const FACULTY_ROWS: &str = "SELECT id, session_id, faculty_id, dean_status, eco_status FROM panel_faculty ORDER BY id";
pub const FACULTY_ROW_BY_ID: &str = "SELECT id, session_id, faculty_id, dean_status, eco_status FROM panel_faculty WHERE id = $1";
pub const SET_DEAN_STATUS: &str = "UPDATE panel_faculty SET dean_status = $2 WHERE id = $1";
pub const SET_ECO_STATUS: &str = "UPDATE panel_faculty SET eco_status = $2 WHERE id = $1";

// ---- department rows (Department → Dean)
pub const DEPARTMENT_ROWS: &str = "SELECT id, session_id, department_id, status, note FROM panel_departments ORDER BY id";
pub const DEPARTMENT_ROW_BY_ID: &str = "SELECT id, session_id, department_id, status, note FROM panel_departments WHERE id = $1";
pub const DEPARTMENT_ROW_FOR: &str =
    "SELECT id, session_id, department_id, status, note FROM panel_departments WHERE session_id = $1 AND department_id = $2";
pub const SET_DEPARTMENT_STATUS: &str = "UPDATE panel_departments SET status = $2, note = $3 WHERE id = $1";

// ---- members
pub const MEMBERS_OF_SESSION: &str =
    "SELECT id, session_id, department_id, teacher_id, member_type FROM panel_members WHERE session_id = $1 ORDER BY id";
pub const MEMBER_BY_ID: &str = "SELECT id, session_id, department_id, teacher_id, member_type FROM panel_members WHERE id = $1";
pub const MEMBER_COUNTS: &str =
    "SELECT session_id AS key1, department_id AS key2, COUNT(*) AS n FROM panel_members GROUP BY session_id, department_id";
pub const INSERT_MEMBER: &str =
    "INSERT INTO panel_members (session_id, department_id, teacher_id, member_type) VALUES ($1, $2, $3, $4) RETURNING id";
pub const DELETE_MEMBER: &str = "DELETE FROM panel_members WHERE id = $1";

/// Teachers selectable for a department: members of every panel session in which
/// the Dean approved that department's panel (first appearance order).
pub const PANEL_CANDIDATES: &str = "
SELECT pm.teacher_id
FROM panel_members pm
JOIN panel_departments pd ON pd.session_id = pm.session_id AND pd.department_id = pm.department_id
WHERE pm.department_id = $1 AND pd.status = 'Approved'
GROUP BY pm.teacher_id
ORDER BY MIN(pm.id)";

pub const DEPARTMENT_HAS_APPROVED_PANEL: &str =
    "SELECT EXISTS (SELECT 1 FROM panel_departments WHERE department_id = $1 AND status = 'Approved')";
