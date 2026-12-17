//! `portalctl` - the "sudo-like" admin CLI. Privileged actions run only through this tool,
//! invoked with `docker exec <container> portalctl ...`; there is no web route for them.
//! Vendor-only commands (`keygen`, `issue`) need the private key, which never ships to schools.

mod commands;
mod seed;
mod seed_adaptation;
mod seed_extra;
mod seed_homework;
mod seed_podstawa;
mod seed_round;
mod seed_school;
mod seed_studio;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "portalctl", about = "Planer portal admin CLI")]
struct Cli {
    /// Owner database URL (migrations / admin tasks).
    #[arg(long, env = "DATABASE_URL", global = true, hide_env_values = true)]
    database_url: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Vendor: generate an Ed25519 key pair.
    Keygen,
    /// Vendor: sign a licence and print the activation code.
    Issue {
        #[arg(long)]
        key_id: String,
        /// File with the base64 private key.
        #[arg(long)]
        private_key_file: String,
        #[arg(long)]
        school_id: uuid::Uuid,
        /// The school's name - or, for a teacher licence, the teacher's name.
        #[arg(long)]
        school_name: String,
        /// school_year | summer
        #[arg(long, default_value = "school_year")]
        kind: String,
        #[arg(long)]
        from: chrono::NaiveDate,
        #[arg(long)]
        to: chrono::NaiveDate,
        /// 0 = unlimited. Default: 0 for a school, 2 for a teacher (Phase 24 E).
        #[arg(long)]
        max_teachers: Option<u32>,
        /// Phase 24 E: school | teacher (an individual licence bought by a teacher; up to two
        /// users, each a teacher and an admin).
        #[arg(long, default_value = "school")]
        holder: String,
    },
    /// Run database migrations.
    Migrate,
    /// Create a school and print its id.
    CreateSchool {
        #[arg(long)]
        name: String,
    },
    /// List schools.
    ListSchools,
    /// Create a user (omit --school-id for a super admin). Prints a temporary password.
    CreateUser {
        #[arg(long)]
        school_id: Option<uuid::Uuid>,
        #[arg(long)]
        email: String,
        #[arg(long)]
        name: String,
        /// super_admin | school_admin | teacher
        #[arg(long)]
        role: String,
    },
    /// Set a user's password and clear the forced change (e.g. demo accounts).
    SetPassword {
        #[arg(long)]
        email: String,
        #[arg(long)]
        password: String,
    },
    /// Install an activation code (verified against PORTAL_LICENCE_PUBKEYS).
    InstallLicence {
        #[arg(long)]
        code: String,
    },
    /// Demo only: load the showcase class from a JSON file (`-` = stdin). Not for real schools.
    SeedDemo {
        /// Activation code of the demo school (school id and name are taken from it).
        #[arg(long)]
        code: String,
        #[arg(long)]
        teacher_email: String,
        #[arg(long)]
        teacher_password: String,
        #[arg(long, default_value = "-")]
        content: String,
    },
    /// Load a podstawa programowa version (JSON converted from the official text) and notify
    /// the plans it changes (`-` = stdin).
    ImportPodstawa {
        #[arg(long, default_value = "-")]
        file: String,
    },
    /// Reset the licence clock guard after a genuine clock correction.
    ClockReset,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    commands::run(cli.cmd, cli.database_url).await
}
