//! Reference data (faculties, departments, halls, teachers) with name lookups.

use sqlx::PgPool;

use crate::{
    models::*,
    repository::{self, refs::RefData},
    utils::AppResult,
};

pub struct Refs(pub RefData);

impl Refs {
    pub async fn load(pool: &PgPool) -> AppResult<Self> {
        Ok(Refs(repository::refs::load(pool).await?))
    }

    pub fn teacher(&self, id: i64) -> Option<&Teacher> {
        self.0.teachers.iter().find(|t| t.id == id)
    }
    pub fn teachers(&self) -> &[Teacher] {
        &self.0.teachers
    }
    pub fn t_name(&self, id: Option<i64>) -> String {
        id.and_then(|i| self.teacher(i)).map(|t| t.name.clone()).unwrap_or_else(|| "—".into())
    }
    pub fn dept(&self, id: i64) -> Option<&Department> {
        self.0.departments.iter().find(|d| d.id == id)
    }
    pub fn departments(&self) -> &[Department] {
        &self.0.departments
    }
    pub fn dept_code(&self, id: i64) -> String {
        self.dept(id).map(|d| d.code.clone()).unwrap_or_else(|| "—".into())
    }
    pub fn dept_name(&self, id: i64) -> String {
        self.dept(id).map(|d| d.name.clone()).unwrap_or_else(|| "—".into())
    }
    pub fn dept_ids_of_faculty(&self, fac: i64) -> Vec<i64> {
        self.0.departments.iter().filter(|d| d.faculty_id == fac).map(|d| d.id).collect()
    }

    pub fn faculty(&self, id: i64) -> Option<&Faculty> {
        self.0.faculties.iter().find(|f| f.id == id)
    }
    pub fn faculties(&self) -> &[Faculty] {
        &self.0.faculties
    }
    pub fn hall_name(&self, id: i64) -> String {
        self.0.halls.iter().find(|h| h.id == id).map(|h| h.name.clone()).unwrap_or_else(|| "—".into())
    }
    pub fn halls(&self) -> &[Hall] {
        &self.0.halls
    }

    pub fn student_ref(&self, s: &Student, dept_id: i64) -> StudentRef {
        StudentRef {
            id: s.id,
            registration_no: s.registration_no.clone(),
            name: s.name.clone(),
            gender: s.gender.clone(),
            hall_id: s.hall_id,
            hall_name: self.hall_name(s.hall_id),
            attendance: s.attendance,
            department_code: self.dept_code(dept_id),
        }
    }
}
