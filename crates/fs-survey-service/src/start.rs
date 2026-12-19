//! What the module tells the shell of every module service about its start.
//!
//! Pattern: Factory Method (`DoorStart::doors`) over the one `fs_module_survey::build`, the same call a linked program makes
//! through the maker (define once). Until the person module brings its ports, every answer counts as an AI and no token is
//! issued (the module's own limit, README).

use std::io;

use fs_kernel_service_shell::{About, DoorStart, ModuleName, ModuleService};
use fs_module_survey::core::PROVIDER;
use fs_module_survey::core::SurveyCore;
use fs_rpc::{Guarded, ServerIdentity, Start};

/// The survey module as a service.
#[derive(Clone, Copy, Debug, Default)]
pub struct SurveyModule;

impl ModuleService for SurveyModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(PROVIDER)
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new("fs-survey-service", env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the surveys of the person (the creator only sees and changes a survey) from the store objects.db in the data folder.",
        )
    }
}

impl DoorStart for SurveyModule {
    type Doors = Guarded<SurveyCore>;

    async fn doors(&self, start: &Start) -> io::Result<Self::Doors> {
        fs_module_survey::build(start).await
    }
}
