pub const FIND_CURRENT: &str = "
SELECT id, username, display_name, role, department_id, faculty_id, hall_id, teacher_id, student_id
FROM users WHERE id = $1";

pub const PASSWORD_HASH_BY_USERNAME: &str = "SELECT id, password_hash FROM users WHERE username = $1";

/// All users, with a flag for teachers who chair an approved exam committee
/// (used to group the demo user switcher like the prototype).
pub const LIST: &str = "
SELECT u.id, u.username, u.display_name, u.role,
       EXISTS (
         SELECT 1 FROM committee_members cm JOIN exams e ON e.id = cm.exam_id
         WHERE cm.teacher_id = u.teacher_id AND cm.member_type = 1 AND e.committee_status = 'Approved'
       ) AS is_committee_chair
FROM users u ORDER BY u.id";
