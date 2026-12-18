use std::path::PathBuf;

use crate::commands::check::record::Record;
use crate::commands::check::writer::csv::CsvWriter;
use crate::commands::check::writer::dvrf::DvrfWriter;
use crate::commands::check::writer::text::TextWriter;
use crate::error::CliError;
use crate::utils::{WriterBuilder, has_extension};

mod csv;
mod dvrf;
mod text;

pub(crate) enum Writer {
    Text(Box<TextWriter>),
    Csv(Box<CsvWriter>),
    Dvrf(Box<DvrfWriter>),
}

impl Writer {
    pub(crate) fn try_from_path_or_stdout(
        output: Option<PathBuf>,
    ) -> Result<Self, CliError> {
        let wtr = WriterBuilder::default()
            .try_from_path_or_stdout(output.clone())?;

        let is = |ext| {
            output.as_ref().is_some_and(|p| has_extension(p, ext))
        };

        // Use DVRF output by default (incl. `*.json`)
        let writer = if output.is_none() || is("csv") {
            CsvWriter::from_writer(wtr)?.into()
        } else if is("txt") {
            TextWriter::from_writer(wtr)?.into()
        } else {
            DvrfWriter::from_writer(wtr)?.into()
        };

        Ok(writer)
    }

    pub(crate) fn write_record(
        &mut self,
        record: Record,
    ) -> Result<(), CliError> {
        match self {
            Self::Text(wtr) => wtr.write_record(record),
            Self::Csv(wtr) => wtr.write_record(record),
            Self::Dvrf(wtr) => wtr.write_record(record),
        }
    }

    pub(crate) fn finish(self) -> Result<(), CliError> {
        match self {
            Self::Text(wtr) => wtr.finish(),
            Self::Csv(wtr) => wtr.finish(),
            Self::Dvrf(wtr) => wtr.finish(),
        }
    }
}
