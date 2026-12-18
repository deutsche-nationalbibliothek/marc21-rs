use std::io::Write;

use crate::commands::check::record::Record;
use crate::commands::check::writer::Writer;
use crate::error::CliError;
use crate::utils;

pub(crate) struct TextWriter {
    wtr: utils::Writer,
}

impl TextWriter {
    /// Creates a new TextWriter from an already configured Writer.
    pub(crate) fn from_writer(
        wtr: utils::Writer,
    ) -> Result<Self, CliError> {
        Ok(Self { wtr })
    }

    /// Writes the record to the writer.
    pub(crate) fn write_record(
        &mut self,
        record: Record,
    ) -> Result<(), CliError> {
        // The purpose of this text format is to output a list of
        // control numbers. At this point, records that do not have a
        // control number are (for now) ignored. This behavior will be
        // reviewed again in 2027.
        if let Some(cn) = record.control_number {
            writeln!(self.wtr, "{}", cn)?;
        }

        Ok(())
    }

    /// Finish the underlying writer.
    pub(crate) fn finish(self) -> Result<(), CliError> {
        self.wtr.finish()?;
        Ok(())
    }
}

impl From<TextWriter> for Writer {
    fn from(wtr: TextWriter) -> Self {
        Writer::Text(Box::new(wtr))
    }
}
