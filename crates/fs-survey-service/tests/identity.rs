//! What the service tells the shell about itself: the module name (socket and data folder follow from it) and the program.

use fs_kernel_service_shell::ModuleService;
use fs_survey_service::SurveyModule;

#[test]
fn the_module_is_named_surveys() {
    let module = SurveyModule;
    assert_eq!(module.identity().program, "fs-survey-service");
    assert_eq!(
        module.module(),
        fs_kernel_service_shell::ModuleName::new("surveys")
    );
}
