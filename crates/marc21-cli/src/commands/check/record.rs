use crate::commands::check::level::Level;

#[derive(Debug)]
pub(crate) struct Record {
    pub(crate) control_number: Option<String>,
    pub(crate) position: String,
    pub(crate) level: Level,
    pub(crate) message: String,
    pub(crate) rule: String,
}
