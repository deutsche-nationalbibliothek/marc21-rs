use jiff::civil;
use marc21::{ByteRecord, Path, QueryOptions};
use serde::Deserialize;

use crate::commands::check::validator::{CommonOpts, Outcome};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[serde(deny_unknown_fields)]
pub(crate) struct Datetime {
    path: Path,

    #[serde(default = "default_fmt")]
    format: String,

    #[serde(flatten)]
    common: CommonOpts,
}

fn default_fmt() -> String {
    "%Y-%m-%d".into()
}

impl Datetime {
    pub(crate) fn is_valid(
        &self,
        record: &ByteRecord,
    ) -> Option<Outcome> {
        let mut outcome = Outcome::default();
        let options = Default::default();

        if let Some(ref matcher) = self.common.scope
            && !matcher.is_match(record, &options)
        {
            return None;
        }

        let options = QueryOptions::from(options);

        for value in record.path(&self.path, &options) {
            if civil::DateTime::strptime(&self.format, &value).is_err()
            {
                outcome.add_value(value.to_str_lossy());
                outcome.is_error(true);
            }
        }

        if self.common.invert_match {
            outcome.invert();
        }

        Some(outcome)
    }
}
