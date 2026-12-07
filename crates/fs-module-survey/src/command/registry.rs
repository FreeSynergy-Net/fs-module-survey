//! The list of the commands.
//!
//! Pattern: Registry – the only place that names them.

use fs_interfaces::object::{Handler, Handlers, Refused};

use super::unit::Of;
use super::{invite, logic, question, respond, step, survey, trash};
use crate::ports::Ports;
use crate::store::Store;

/// The commands of this module over `ports` ([`Ports::default`] fails closed).
///
/// # Errors
/// A key is registered twice.
pub fn handlers(ports: &Ports) -> Result<Handlers<Store>, Refused> {
    let mut all = Handlers::<Store>::new();
    let list: [Box<dyn Handler<Store>>; 20] = [
        Of::boxed(survey::Create),
        Of::boxed(survey::Update),
        Of::boxed(survey::Classify),
        Of::boxed(question::Add),
        Of::boxed(question::Update),
        Of::boxed(question::Move),
        Of::boxed(question::Remove),
        Of::boxed(logic::Set),
        Of::boxed(step::Publish),
        Of::boxed(step::Close),
        Of::boxed(step::Reopen),
        Of::boxed(step::Archive),
        Of::boxed(trash::Delete),
        Of::boxed(trash::Restore),
        Of::boxed(trash::Purge),
        Of::boxed(invite::Invite(ports.clone())),
        Of::boxed(invite::Widen),
        Of::boxed(invite::AllowAi(ports.clone())),
        Of::boxed(respond::Submit(ports.clone())),
        Of::boxed(respond::Save(ports.clone())),
    ];
    for h in list {
        all.register(h)?;
    }
    Ok(all)
}
