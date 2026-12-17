//! Route tables. `open` routes stay reachable in locked mode; `gated` routes need a licence.

mod adapt;
mod admin_export;
mod admin_keys;
mod admin_users;
mod ai_settings;
mod assessment_results;
mod assessments;
mod auth;
mod calendar;
mod class_access;
mod class_dzialy;
mod class_files;
mod class_year;
mod classes;
mod curriculum;
mod dashboard;
mod export_data;
mod exports;
mod grades;
mod grading;
pub(crate) mod homework;
mod lesson_suggest;
mod lessons;
mod licence;
mod materials;
mod meta;
mod plan;
mod plan_access;
mod plan_blocks;
mod plan_chat;
mod plan_moves;
mod plan_requirements;
mod programme_access;
mod programme_scope;
mod programmes;
mod progress;
mod public_class;
mod public_round;
mod pupils;
mod reference;
mod requirements;
mod roster;
mod rozklad_import;
pub(crate) mod studio;
mod v1;
mod year;

use crate::state::AppState;
use axum::Router;
use axum::routing::{get, post, put};

/// Phase 23 Stage 1: the pupils' API of a class code - all the pupils' pages call, and all the
/// kit's pupils-only port serves (`crate::pupil_router`).
pub fn pupils_public() -> Router<AppState> {
    Router::new()
        // Phase 11 public student page (CR-04): own checks of feature, licence and limits.
        // Phase 27 (the pilot teacher's test 3: "Link nie działa"): on the kit's pupils-only port too - the
        // link "Zaprojektujmy z uczniami" is opened on the pupils' phones.
        .route(
            "/api/public/round/{token}",
            get(public_round::get).post(public_round::post),
        )
        .route("/api/public/class/{code}", get(public_class::class))
        .route(
            "/api/public/class/{code}/lessons/{id}",
            get(public_class::lesson),
        )
        // Phase 23 Stage 2: the pupil signs in with register number and PIN.
        .route(
            "/api/public/class/{code}/pupil",
            get(homework::pupil::me)
                .post(homework::pupil::sign_in)
                .delete(homework::pupil::sign_out),
        )
        // Phase 23 Stage 3: what a signed-in pupil saves to their number.
        .merge(adapt::pupil_routes())
        // Phase 23 Stage 2, step H4: the pupil's homework.
        .route(
            "/api/public/class/{code}/homework",
            get(homework::pupil_work::list),
        )
        .route(
            "/api/public/class/{code}/homework/{hid}",
            get(homework::pupil_work::get),
        )
        .route(
            "/api/public/class/{code}/homework/{hid}/start",
            post(homework::pupil_work::start),
        )
        .route(
            "/api/public/class/{code}/homework/{hid}/answers",
            put(homework::pupil_work::save),
        )
        .route(
            "/api/public/class/{code}/homework/{hid}/submit",
            post(homework::pupil_work::submit),
        )
}

/// Routes available in locked mode: auth, licence, dashboard titles, admin data exit.
pub fn open() -> Router<AppState> {
    Router::new()
        .route("/healthz", get(meta::healthz))
        .route("/api/version", get(meta::version))
        .route("/api/reference", get(reference::reference))
        .route("/api/demo", get(meta::demo))
        .route("/api/meta/features", get(meta::features))
        .route("/api/meta/status", get(meta::status))
        .route("/api/progress/{id}", get(progress::get))
        // Phase 23 Stage 1: the pupils' pages of a class code (own checks of feature, code,
        // licence and limits; nothing about a pupil is kept).
        .merge(pupils_public())
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/auth/me", get(auth::me))
        .route("/api/auth/password", post(auth::change_password))
        .route("/api/auth/ui-level", put(auth::set_ui_level))
        .route("/api/licence", get(licence::status).post(licence::install))
        .route("/api/dashboard", get(dashboard::items))
        .route("/api/admin/export", get(admin_export::export))
        // Public API v1: API-key auth with its own licence check (no session).
        .route("/api/v1/classes", get(v1::classes))
        .route("/api/v1/classes/{id}", get(v1::class_detail))
        .route("/api/v1/classes/{id}/lessons", get(v1::lessons))
        .route("/api/v1/classes/{id}/calendar.ics", get(v1::calendar_ics))
}

/// Routes that require an active licence.
pub fn gated() -> Router<AppState> {
    Router::new()
        .merge(studio::routes())
        // Phase 21: the AI assistant (own Claude / OpenAI key) and jobs waiting for its limits.
        .route("/api/ai", get(ai_settings::get))
        .route(
            "/api/ai/own",
            put(ai_settings::put_own).delete(ai_settings::clear_own),
        )
        .route(
            "/api/ai/school",
            put(ai_settings::put_school).delete(ai_settings::clear_school),
        )
        .route("/api/ai/check", post(ai_settings::check_key))
        .route("/api/ai/paused", get(ai_settings::paused))
        .route("/api/ai/resume", post(ai_settings::resume))
        .merge(year::routes())
        .route(
            "/api/classes/{id}/students",
            get(roster::list).post(roster::add).delete(roster::clear),
        )
        .route("/api/classes/{id}/students/profile", get(roster::profile))
        .route("/api/grading/scale", get(grading::get).put(grading::put))
        .route("/api/grading/templates", get(grading::templates))
        .route(
            "/api/classes/{id}/assessments",
            get(assessments::list).post(assessments::create),
        )
        .route(
            "/api/classes/{id}/assessments/from-design/{design_id}",
            post(assessment_results::from_design),
        )
        .route(
            "/api/assessments/{aid}",
            axum::routing::put(assessments::update).delete(assessments::delete),
        )
        .route(
            "/api/assessments/{aid}/entries",
            axum::routing::put(assessment_results::entries),
        )
        .route("/api/classes/{id}/grades", get(grades::summary))
        .route("/api/classes/{id}/grades.csv", get(grades::csv))
        .route(
            "/api/classes/{id}/students/{sid}",
            axum::routing::put(roster::update).delete(roster::delete),
        )
        .route(
            "/api/admin/api-keys",
            get(admin_keys::list).post(admin_keys::create),
        )
        .route(
            "/api/admin/api-keys/{id}",
            axum::routing::delete(admin_keys::revoke),
        )
        .route(
            "/api/admin/users",
            get(admin_users::list).post(admin_users::create),
        )
        .route("/api/calendar/defaults", post(calendar::defaults))
        .route("/api/calendar/preview", post(calendar::preview))
        .route("/api/classes", get(classes::list).post(classes::create))
        .route(
            "/api/classes/{id}",
            get(classes::get)
                .put(classes::update)
                .delete(classes::delete),
        )
        .route("/api/classes/{id}/schedule", get(classes::schedule))
        // Phase 25 B4: "Działy w tym roku".
        .route(
            "/api/classes/{id}/dzialy",
            get(class_dzialy::get).put(class_dzialy::set),
        )
        // Phase 24 D: the next school year, the notice on the old class, the archive.
        .route("/api/classes/{id}/next-year", post(class_year::next_year))
        .route("/api/classes/{id}/next-year/keep", post(class_year::keep))
        .route(
            "/api/classes/{id}/archived",
            axum::routing::put(class_year::archive),
        )
        // Phase 23 Stage 1: the class's card "Uczniowie" (code, meeting link, shared lessons).
        .route("/api/classes/{id}/pupils", get(pupils::get))
        .route(
            "/api/classes/{id}/pupils/code",
            post(pupils::renew).put(pupils::update),
        )
        .route("/api/classes/{id}/pupils/qr.svg", get(pupils::qr))
        // Phase 23 Stage 2: register numbers and PINs.
        .route(
            "/api/classes/{id}/seats",
            get(homework::seats::list).post(homework::seats::create),
        )
        .route("/api/classes/{id}/seats/pins", post(homework::seats::renew))
        .route(
            "/api/classes/{id}/seats/{number}",
            axum::routing::delete(homework::seats::delete),
        )
        // Phase 23 Stage 3: adapting to each pupil.
        .merge(adapt::teacher_routes())
        // Phase 23 Stage 2, step H3: the class's homework (from a pack or a loaded exam).
        .route(
            "/api/classes/{id}/homework",
            get(homework::teacher::list).post(homework::teacher_new::create),
        )
        .route(
            "/api/classes/{id}/homework/packs",
            get(homework::teacher_new::packs),
        )
        .route(
            "/api/classes/{id}/homework/exam-text",
            post(homework::teacher_new::exam_text).layer(axum::extract::DefaultBodyLimit::max(
                studio::extract::FILE_BYTES + 64 * 1024,
            )),
        )
        .route(
            "/api/classes/{id}/homework/{hid}",
            get(homework::teacher::get)
                .put(homework::teacher::update)
                .delete(homework::teacher::delete),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/give",
            post(homework::teacher::give).delete(homework::teacher::take_back),
        )
        // Phase 23 Stage 2, step H5: the teacher's review, the assistant's draft, the CSV.
        .route(
            "/api/classes/{id}/homework/{hid}/work",
            get(homework::review::list),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/work/{sid}",
            put(homework::review::save),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/work/{sid}/draft",
            post(homework::review_ai::draft),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/work/{sid}/prompt",
            get(homework::review_ai::prompt),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/work/{sid}/paste",
            post(homework::review_ai::paste),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/csv",
            get(homework::review::csv),
        )
        // Phase 23 Stage 2, step H6: pupils' data kept with the teacher's approval.
        .route("/api/homework/retention", get(homework::retention::due))
        .route(
            "/api/classes/{id}/pupil-data",
            get(homework::retention::get).delete(homework::retention::delete),
        )
        .route(
            "/api/classes/{id}/pupil-data/keep",
            post(homework::retention::keep),
        )
        .route(
            "/api/classes/{id}/programme",
            get(programmes::get).post(programmes::create),
        )
        .route(
            "/api/classes/{id}/programme/semesters",
            get(programme_scope::semesters),
        )
        .route(
            "/api/programmes/{id}/outline",
            axum::routing::put(programmes::update_outline),
        )
        .route("/api/programmes/{id}/approve", post(programmes::approve))
        .route(
            "/api/programmes/{id}/regenerate-outline",
            post(programmes::regenerate),
        )
        .route("/api/programmes/{id}/lessons", get(lessons::list))
        // Phase 22 (B5): the plan in the teacher's own ChatGPT or Claude chat.
        .route("/api/programmes/{id}/chat/prompt", get(plan_chat::prompt))
        .route("/api/programmes/{id}/chat/paste", post(plan_chat::paste))
        .route("/api/programmes/{id}/chat/mode", post(plan_chat::mode))
        .route(
            "/api/lessons/{id}",
            axum::routing::put(lessons::update).delete(plan_moves::remove),
        )
        .route("/api/lessons/{id}/suggest", post(lesson_suggest::suggest))
        // Phase 17: the teacher's own rozkład as the plan.
        .route("/api/rozklad/parse", post(rozklad_import::parse_text))
        .route(
            "/api/classes/{id}/files/{file_id}/text",
            get(rozklad_import::file_text),
        )
        .route(
            "/api/classes/{id}/programme/import",
            post(rozklad_import::import),
        )
        .route("/api/programmes/{id}/fill", post(rozklad_import::fill))
        // Phase 25 B6: "Przypisz wymagania z nowej podstawy" / "Nie teraz".
        .route(
            "/api/programmes/{id}/requirements",
            post(plan_requirements::queue).delete(plan_requirements::dismiss),
        )
        .route(
            "/api/classes/{id}/files",
            get(class_files::list).post(class_files::upload).layer(
                axum::extract::DefaultBodyLimit::max(class_files::FILE_LIMIT + 64 * 1024),
            ),
        )
        .route(
            "/api/classes/{id}/files/{file_id}",
            get(class_files::download).delete(class_files::delete),
        )
        .route("/api/programmes/{id}/export/{name}", get(exports::download))
        .route(
            "/api/programmes/{id}/materials",
            get(materials::list).post(materials::generate),
        )
        .route(
            "/api/programmes/{id}/materials/{unit}",
            axum::routing::put(materials::update),
        )
        .route(
            "/api/programmes/{id}/units/{index}/regenerate",
            post(exports::regenerate_unit),
        )
}
