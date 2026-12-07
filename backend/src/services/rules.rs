//! Pure business rules (no database). Ported 1:1 from the prototype's core.js.

use crate::models::Application;

pub fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// Class-attendance mark from LMS attendance %, scaled to `max`.
/// ≥90 → 5/5, ≥85 → 4.5, ≥80 → 4, ≥75 → 3.5, ≥70 → 3, ≥65 → 2.5, ≥60 → 2, else 0.
pub fn attendance_mark(pct: i32, max: f64) -> f64 {
    const STEPS: [(i32, f64); 7] = [(90, 5.0), (85, 4.5), (80, 4.0), (75, 3.5), (70, 3.0), (65, 2.5), (60, 2.0)];
    match STEPS.iter().find(|(p, _)| pct >= *p) {
        Some((_, m)) => round1(m / 5.0 * max),
        None => 0.0,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grade {
    pub letter: &'static str,
    pub gp: f64,
}

/// University grading: A+ ≥80 … D ≥40, F below.
pub fn grade(pct: f64) -> Grade {
    const G: [(f64, &str, f64); 9] = [
        (80.0, "A+", 4.0),
        (75.0, "A", 3.75),
        (70.0, "A-", 3.5),
        (65.0, "B+", 3.25),
        (60.0, "B", 3.0),
        (55.0, "B-", 2.75),
        (50.0, "C+", 2.5),
        (45.0, "C", 2.25),
        (40.0, "D", 2.0),
    ];
    match G.iter().find(|(p, _, _)| pct >= *p) {
        Some((_, l, gp)) => Grade { letter: l, gp: *gp },
        None => Grade { letter: "F", gp: 0.0 },
    }
}

/// Department suggestion from attendance: ≥75 Collegiate, 60–74 Non-collegiate, <60 Dis-collegiate.
pub fn suggest_collegiate(pct: i32) -> &'static str {
    if pct >= 75 {
        "Collegiate"
    } else if pct >= 60 {
        "Non_Collegiate"
    } else {
        "Dis_Collegiate"
    }
}

/// Eligible = hall approved AND (collegiate OR non/dis-collegiate with the fine paid).
pub fn is_eligible(a: &Application) -> bool {
    a.hall_status == "Approved"
        && (a.dept_status == "Collegiate"
            || (matches!(a.dept_status.as_str(), "Non_Collegiate" | "Dis_Collegiate") && a.fee_status == "Paid"))
}

/// Fee status after a department decision.
pub fn fee_after_decision(decision: &str, current_fee: &str) -> &'static str {
    if decision == "Collegiate" {
        "Not_Required"
    } else if current_fee == "Paid" {
        "Paid"
    } else {
        "Due"
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScriptResult {
    pub mark: Option<f64>,
    /// "" | "pending" (first/second not finalized) | "third" (third examiner needed) | "3rd" (third examiner used)
    pub note: &'static str,
}

/// Final-exam mark from the first/second/third examiner marks (only finalized top sheets count).
/// If first and second differ by at most 20% of `max` → their average.
/// Otherwise the third examiner's mark is averaged with the closer of first/second.
pub fn combine_scripts(first: Option<f64>, second: Option<f64>, third: Option<f64>, max: f64) -> ScriptResult {
    let (a, b) = match (first, second) {
        (Some(a), Some(b)) => (a, b),
        _ => return ScriptResult { mark: None, note: "pending" },
    };
    if (a - b).abs() <= max * 0.2 {
        return ScriptResult { mark: Some(round1((a + b) / 2.0)), note: "" };
    }
    let c = match third {
        Some(c) => c,
        None => return ScriptResult { mark: None, note: "third" },
    };
    let closer = if (c - a).abs() <= (c - b).abs() { a } else { b };
    ScriptResult { mark: Some(round1((c + closer) / 2.0)), note: "3rd" }
}

/// Exam fee shown on the form: Tk 50 per course + Tk 200 centre fee.
pub fn exam_fee(courses: usize) -> i64 {
    50 * courses as i64 + 200
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn app(dept: &str, hall: &str, fee: &str) -> Application {
        Application {
            id: 1,
            exam_id: 1,
            student_id: 1,
            roll: 1,
            applied_at: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            dept_status: dept.into(),
            hall_status: hall.into(),
            fee_status: fee.into(),
            paid_on: None,
            receipt: None,
        }
    }

    #[test]
    fn attendance_steps() {
        assert_eq!(attendance_mark(96, 5.0), 5.0);
        assert_eq!(attendance_mark(88, 5.0), 4.5);
        assert_eq!(attendance_mark(72, 5.0), 3.0);
        assert_eq!(attendance_mark(60, 5.0), 2.0);
        assert_eq!(attendance_mark(55, 5.0), 0.0);
        assert_eq!(attendance_mark(90, 10.0), 10.0);
    }

    #[test]
    fn grades() {
        assert_eq!(grade(80.0).letter, "A+");
        assert_eq!(grade(79.9).letter, "A");
        assert_eq!(grade(40.0), Grade { letter: "D", gp: 2.0 });
        assert_eq!(grade(39.9), Grade { letter: "F", gp: 0.0 });
    }

    #[test]
    fn collegiate_suggestion() {
        assert_eq!(suggest_collegiate(75), "Collegiate");
        assert_eq!(suggest_collegiate(64), "Non_Collegiate");
        assert_eq!(suggest_collegiate(59), "Dis_Collegiate");
    }

    #[test]
    fn eligibility() {
        assert!(is_eligible(&app("Collegiate", "Approved", "Not_Required")));
        assert!(!is_eligible(&app("Collegiate", "Pending", "Not_Required")));
        assert!(!is_eligible(&app("Non_Collegiate", "Approved", "Due")));
        assert!(is_eligible(&app("Dis_Collegiate", "Approved", "Paid")));
        assert!(!is_eligible(&app("Pending", "Approved", "Not_Required")));
        assert_eq!(fee_after_decision("Collegiate", "Paid"), "Not_Required");
        assert_eq!(fee_after_decision("Non_Collegiate", "Paid"), "Paid");
        assert_eq!(fee_after_decision("Dis_Collegiate", "Not_Required"), "Due");
    }

    #[test]
    fn script_combination() {
        // within 20% of 70 (=14): average
        assert_eq!(combine_scripts(Some(50.0), Some(45.0), None, 70.0).mark, Some(47.5));
        // gap 18 > 14: third examiner needed
        assert_eq!(combine_scripts(Some(58.0), Some(40.0), None, 70.0).note, "third");
        // third 52 is closer to 58 → (52+58)/2 = 55
        assert_eq!(combine_scripts(Some(58.0), Some(40.0), Some(52.0), 70.0), ScriptResult { mark: Some(55.0), note: "3rd" });
        assert_eq!(combine_scripts(Some(58.0), None, None, 70.0).note, "pending");
    }

    #[test]
    fn fee() {
        assert_eq!(exam_fee(6), 500);
    }
}
