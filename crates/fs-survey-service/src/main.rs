//! The program `fs-survey-service`: the composition root of the survey module as a process of its own. The start is the
//! shell of every module service; the owner is the one of the module person.
//!
//! Pattern: Facade - one call, with the owner source of the module person. The service stays up while it waits for its owner.

use std::process::ExitCode;

use fs_kernel_service_shell::{Words, serve_late};
use fs_person_service::installation_source;
use fs_survey_service::SurveyModule;

fn main() -> ExitCode {
    let running = std::env::current_exe().unwrap_or_default();
    serve_late(
        SurveyModule,
        Words::from_env(),
        installation_source(&running),
        std::io::stderr(),
    )
}
