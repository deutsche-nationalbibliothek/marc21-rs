//! Zstandard (`*.zst`) compression.

use std::io::{self, BufRead, BufReader, Read, Write};

use mzstd::{
    Compressor, DecodeOperation, DecoderSessionOwned, DecoderStatus,
    Decompressor, EncoderConfig, EncoderSessionOwned, EncoderStatus,
    Level, Operation, StreamConfig,
};

use super::{Compression, invalid_level};

/// Size of the decoder's input buffer (`ZSTD_DStreamInSize`): a full
/// block plus its header.
const INPUT_BUFFER_SIZE: usize = (1 << 17) + 3;

/// Size of the encoder's output buffer (`ZSTD_CStreamOutSize`): room
/// for a full compressed block, its header and a checksum, so that
/// blocks are compressed straight into it.
const OUTPUT_BUFFER_SIZE: usize = (1 << 17) + ((1 << 17) >> 8) + 3 + 4;

/// Creates a decoder, which decompresses data read from `source`.
pub(super) fn decoder<R: Read>(source: R) -> io::Result<Decoder<R>> {
    Ok(Decoder {
        session: Decompressor::default().into_session(),
        source: BufReader::with_capacity(INPUT_BUFFER_SIZE, source),
        pending_error: None,
    })
}

/// Creates an encoder with the given compression `level`
/// (`-131072..=22`; `None` or `0` select the default level `3`), which
/// writes the compressed data into `sink`.
pub(super) fn encoder<W: Write>(
    sink: W,
    level: Option<i32>,
) -> io::Result<Encoder<W>> {
    let level = match level {
        None => Level::DEFAULT,
        Some(level) => Level::try_from(level).map_err(|_| {
            invalid_level(
                Compression::Zstd,
                level,
                Level::MIN.get()..=Level::MAX.get(),
            )
        })?,
    };

    // Like the `zstd` command line tool, store a checksum of the
    // content, so that corrupt files are detected on reading.
    let config = EncoderConfig::default()
        .with_level(level)
        .with_checksum(true);
    let session = Compressor::new(config)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?
        .into_session(StreamConfig::default());

    Ok(Encoder {
        session,
        sink,
        buffer: vec![0; OUTPUT_BUFFER_SIZE].into_boxed_slice(),
    })
}

/// Decompresses a Zstandard stream read from `R`.
#[derive(Debug)]
pub(super) struct Decoder<R> {
    session: DecoderSessionOwned,
    source: BufReader<R>,
    /// A decode error that is reported after the output decoded before
    /// it has been returned.
    pending_error: Option<io::Error>,
}

impl<R: Read> Read for Decoder<R> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }

        if let Some(error) = self.pending_error.take() {
            return Err(error);
        }

        // Each iteration either returns or has consumed all buffered
        // input, so that `fill_buf` reads more from the source.
        loop {
            let input = self.source.fill_buf()?;
            let operation = if input.is_empty() {
                DecodeOperation::Finish
            } else {
                DecodeOperation::Process
            };

            match self.session.process(input, output, operation) {
                Ok(progress) => {
                    self.source.consume(progress.consumed);
                    if progress.produced > 0
                        || progress.status == DecoderStatus::Finished
                    {
                        return Ok(progress.produced);
                    }
                }
                Err(failure) => {
                    // The session stays failed; later calls report an
                    // error as well.
                    self.source.consume(failure.consumed);
                    let error = io::Error::from(failure.error);
                    if failure.produced == 0 {
                        return Err(error);
                    }

                    self.pending_error = Some(error);
                    return Ok(failure.produced);
                }
            }
        }
    }
}

/// Compresses everything written to it into a Zstandard frame.
///
/// The frame is only complete after [`Encoder::try_finish`] or
/// [`Encoder::finish`].
#[derive(Debug)]
pub(super) struct Encoder<W: Write> {
    session: EncoderSessionOwned,
    sink: W,
    buffer: Box<[u8]>,
}

impl<W: Write> Encoder<W> {
    /// Ends the frame and flushes the sink.
    pub(super) fn try_finish(&mut self) -> io::Result<()> {
        if !self.session.is_finished() {
            self.run(&[], Operation::End)?;
        }

        self.sink.flush()
    }

    /// Ends the frame and returns the sink.
    pub(super) fn finish(mut self) -> io::Result<W> {
        self.try_finish()?;
        Ok(self.sink)
    }

    /// Runs `operation` on `input` until the session needs more
    /// input, writing all compressed output to the sink. Returns the
    /// number of input bytes consumed.
    fn run(
        &mut self,
        mut input: &[u8],
        operation: Operation,
    ) -> io::Result<usize> {
        let mut consumed = 0;

        loop {
            let progress = self
                .session
                .process(input, &mut self.buffer, operation)
                .map_err(io::Error::other)?;

            consumed += progress.consumed;
            input = &input[progress.consumed..];
            self.sink.write_all(&self.buffer[..progress.produced])?;

            match progress.status {
                EncoderStatus::NeedsOutput => {}
                EncoderStatus::Finished => return Ok(consumed),
                EncoderStatus::NeedsInput => {
                    if operation != Operation::Continue
                        || input.is_empty()
                    {
                        return Ok(consumed);
                    }
                }
            }
        }
    }
}

impl<W: Write> Write for Encoder<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.session.is_finished() {
            return Err(io::Error::other(
                "the Zstandard frame has already been finished",
            ));
        }

        self.run(buf, Operation::Continue)
    }

    /// Makes everything written so far decodable (ending the current
    /// block early) and flushes the sink.
    fn flush(&mut self) -> io::Result<()> {
        if !self.session.is_finished() {
            self.run(&[], Operation::Flush)?;
        }

        self.sink.flush()
    }
}
