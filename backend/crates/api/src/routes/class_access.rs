//! Validation and access rules for classes.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use catalog::{QUALIFICATIONS, SCHOOL_TYPES, STUDY_FORMS, SUBJECTS, VOIVODESHIPS, valid};
use domain::{ClassData, ClassInput, Role};
use uuid::Uuid;

/// School of a user who may work with classes (teachers and school admins).
pub fn school_of(cu: &CurrentUser) -> ApiResult<Uuid> {
    match (cu.user.role, cu.user.school_id) {
        (Role::Teacher | Role::SchoolAdmin, Some(id)) => Ok(id),
        _ => Err(ApiError::FORBIDDEN),
    }
}

/// Validate codes, text fields and the calendar; returns the computed schedule size (zero lessons
/// allowed since Phase 21).
pub fn validate(c: &ClassInput) -> ApiResult<calendar::Schedule> {
    let ok = !c.name.trim().is_empty()
        && c.name.chars().count() <= 40
        && valid(SUBJECTS, &c.subject)
        && valid(SCHOOL_TYPES, &c.school_type)
        && valid(STUDY_FORMS, &c.study_form)
        // Phase 21 (the pilot teacher's five fields): the voivodeship only adds the winter holidays.
        && (c.voivodeship.is_empty() || valid(VOIVODESHIPS, &c.voivodeship))
        && c.subject_name
            .as_deref()
            .is_none_or(|n| n.chars().count() <= 80)
        && (1..=8).contains(&c.grade)
        // Phase 25 stage 3b: a variant of the subject's podstawa, when it has variants; stage
        // 4a: of the text the class follows (szkoła podstawowa's depends on grade and year);
        // stage 4b: none in classes I-III (edukacja wczesnoszkolna).
        && c.variant.as_deref().is_none_or(|v| {
            catalog::primary::variants_for(&c.subject, &c.school_type, c.grade, &c.school_year)
                .contains(&v)
        })
        // Phase 24 B: a qualification from the list or the teacher's own ("inna (wpisz)").
        && c.qualification
            .as_deref()
            .is_none_or(|q| catalog::code_or_own(QUALIFICATIONS, q, 120))
        && c.profile
            .as_deref()
            .is_none_or(|p| p.chars().count() <= 200)
        // Phase 24 E: the class's school - one line of the teacher's words.
        && c.school_name
            .as_deref()
            .is_none_or(|s| catalog::code_or_own(&[], s, 120));
    if !ok {
        return Err(ApiError::bad("invalid_class"));
    }
    if calendar::years::get(&c.school_year).is_none() {
        return Err(ApiError::bad("unknown_school_year"));
    }
    // Phase 21: a class may be saved before its timetable is known - the studio does not need
    // it. A year plan asks for it when it is started (`programme_access::lessons`).
    Ok(calendar::compute(&c.calendar)?)
}

/// Phase 24 E: whether the user sees every class of the school - a school admin on a school's
/// licence. On an individual teacher licence both users are admins, yet each sees only their own
/// classes (the user: "each sees their own classes").
pub async fn sees_school(state: &AppState, cu: &CurrentUser) -> ApiResult<bool> {
    if cu.user.role != Role::SchoolAdmin {
        return Ok(false);
    }
    let school_id = school_of(cu)?;
    Ok(crate::gate::holder(state, school_id).await? == licence::LicenceHolder::School)
}

/// Load a class the user may read: own classes, and all of the school for a school admin
/// (`sees_school`).
pub async fn load_readable(state: &AppState, cu: &CurrentUser, id: Uuid) -> ApiResult<ClassData> {
    let school_id = school_of(cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let class = db::classes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    if class.teacher_id != cu.user.id && !sees_school(state, cu).await? {
        return Err(ApiError::NOT_FOUND);
    }
    Ok(class)
}

/// Load a class the user may change: only the owning teacher.
pub async fn load_owned(state: &AppState, cu: &CurrentUser, id: Uuid) -> ApiResult<ClassData> {
    let class = load_readable(state, cu, id).await?;
    if class.teacher_id != cu.user.id {
        return Err(ApiError::FORBIDDEN);
    }
    Ok(class)
}
