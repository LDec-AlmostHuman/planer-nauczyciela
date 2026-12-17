//! Command implementations.

use crate::Cmd;
use anyhow::{Context, Result, bail};
use chrono::Utc;
use licence::keys::parse_signing_key;
use licence::{
    KeyRing, LicenceHolder, LicenceKind, LicencePayload, decode_and_verify, generate_keypair,
    sign_payload,
};
use uuid::Uuid;

async fn pool(url: Option<String>) -> Result<db::Db> {
    let url = url.context("DATABASE_URL is required for this command")?;
    Ok(db::connect(&url, 2).await?)
}

/// Execute one command.
pub async fn run(cmd: Cmd, url: Option<String>) -> Result<()> {
    match cmd {
        Cmd::Keygen => {
            let (private, public) = generate_keypair();
            println!("private (keep secret, vendor only): {private}");
            println!("public  (PORTAL_LICENCE_PUBKEYS=<key_id>:<public>): {public}");
        }
        Cmd::Issue {
            key_id,
            private_key_file,
            school_id,
            school_name,
            kind,
            from,
            to,
            max_teachers,
            holder,
        } => {
            let key = parse_signing_key(&std::fs::read_to_string(&private_key_file)?)?;
            let holder = match holder.as_str() {
                "school" => LicenceHolder::School,
                "teacher" => LicenceHolder::Teacher,
                other => bail!("unknown holder {other} (school | teacher)"),
            };
            let kind = match kind.as_str() {
                "school_year" => LicenceKind::SchoolYear,
                "summer" => LicenceKind::Summer,
                other => bail!("unknown kind {other}"),
            };
            let payload = LicencePayload {
                v: 1,
                licence_id: Uuid::new_v4(),
                key_id,
                school_id,
                school_name,
                kind,
                valid_from: from,
                valid_to: to,
                max_teachers: max_teachers.unwrap_or(holder.default_max_teachers()),
                holder,
                issued_at: Utc::now(),
            };
            println!("{}", sign_payload(&payload, &key));
        }
        Cmd::Migrate => {
            db::migrate(&pool(url).await?).await?;
            println!("migrations applied");
        }
        Cmd::CreateSchool { name } => {
            let p = pool(url).await?;
            let mut tx = db::system_tx(&p).await?;
            let s = db::schools::create(&mut tx, &name).await?;
            tx.commit().await?;
            println!("{}", s.id);
        }
        Cmd::ListSchools => {
            let p = pool(url).await?;
            let mut tx = db::system_tx(&p).await?;
            for s in db::schools::list(&mut tx).await? {
                println!("{}  {}", s.id, s.name);
            }
            tx.commit().await?;
        }
        Cmd::CreateUser {
            school_id,
            email,
            name,
            role,
        } => {
            let role = domain::Role::parse(&role).context("unknown role")?;
            let temp = api::auth::password::temporary();
            let hash = api::auth::password::hash(&temp).context("hashing failed")?;
            let p = pool(url).await?;
            let mut tx = db::system_tx(&p).await?;
            let new = db::users::NewUser {
                school_id,
                email: &email,
                full_name: &name,
                role,
                password_hash: &hash,
                must_change_password: true,
            };
            let u = db::users::create(&mut tx, &new).await?;
            tx.commit().await?;
            println!("user {} created, temporary password: {temp}", u.id);
        }
        Cmd::SetPassword { email, password } => {
            anyhow::ensure!(
                password.chars().count() >= api::auth::password::MIN_LEN,
                "password too short"
            );
            let hash = api::auth::password::hash(&password).context("hashing failed")?;
            let p = pool(url).await?;
            let mut tx = db::system_tx(&p).await?;
            let (user, _) = db::users::find_for_login(&mut tx, &email)
                .await?
                .context("unknown user")?;
            db::users::set_password(&mut tx, user.id, &hash).await?;
            db::audit::record(
                &mut tx,
                user.school_id,
                Some(user.id),
                "password_set_cli",
                serde_json::json!({}),
            )
            .await?;
            tx.commit().await?;
            println!("password set for {email}");
        }
        Cmd::InstallLicence { code } => {
            let ring =
                KeyRing::parse(&std::env::var("PORTAL_LICENCE_PUBKEYS").unwrap_or_default())?;
            let payload = decode_and_verify(&code, &ring)?;
            let compact: String = code.split_whitespace().collect();
            let p = pool(url).await?;
            let mut tx = db::system_tx(&p).await?;
            let added = db::licences::install(&mut tx, &payload, &compact, None).await?;
            let detail =
                serde_json::json!({ "licence_id": payload.licence_id, "via": "portalctl" });
            db::audit::record(
                &mut tx,
                Some(payload.school_id),
                None,
                "licence_installed",
                detail,
            )
            .await?;
            tx.commit().await?;
            println!(
                "{} {} -> {}",
                if added {
                    "installed"
                } else {
                    "already installed"
                },
                payload.valid_from,
                payload.valid_to
            );
        }
        Cmd::SeedDemo {
            code,
            teacher_email,
            teacher_password,
            content,
        } => {
            let text = if content == "-" {
                std::io::read_to_string(std::io::stdin())?
            } else {
                std::fs::read_to_string(&content)?
            };
            crate::seed::seed(
                &pool(url).await?,
                &code,
                &teacher_email,
                &teacher_password,
                &text,
            )
            .await?;
        }
        Cmd::ImportPodstawa { file } => {
            let text = if file == "-" {
                std::io::read_to_string(std::io::stdin())?
            } else {
                std::fs::read_to_string(&file)?
            };
            let n = api::podstawa::import(&pool(url).await?, &text).await?;
            println!("done, {n} programmes notified");
        }
        Cmd::ClockReset => {
            let p = pool(url).await?;
            let mut tx = db::system_tx(&p).await?;
            db::state::delete(&mut tx, db::state::CLOCK_LAST_SEEN).await?;
            db::audit::record(&mut tx, None, None, "clock_reset", serde_json::json!({})).await?;
            tx.commit().await?;
            println!("clock guard reset");
        }
    }
    Ok(())
}
