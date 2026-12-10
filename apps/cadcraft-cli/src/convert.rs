use super::args::ConvertArgs;
use super::error::Result;
use super::output::{Streams, export_framed, export_window, read_note_messages, skipped_message, undrawn_message};
use super::{lilim, open, unicode};
use cadcraft_engine::Session;

pub(crate) fn convert(a: &ConvertArgs, io: &mut Streams) -> Result {
    let i = unicode(&a.input)?;
    let framing = a.framing.framing();
    let mut s = Session::empty();
    open(&mut s, &a.input)?;
    let d = s.doc()?;
    for m in read_note_messages(d, i).into_iter().chain(skipped_message(d, i)) {
        io.errln(format_args!("{m}"));
    }
    if cadcraft_io::is_image(&a.output)
        && let Some(m) = undrawn_message(s.doc()?, i)
    {
        io.errln(format_args!("{m}"));
    }
    // `.lilim` is not one of the writers an image or a DXF goes through: it is built here, from the
    // drawing's own DXF.
    let out = unicode(&a.output)?;
    if lilim::is_lilim(out) {
        let bytes = lilim::write(s.doc()?, out).map_err(crate::error::CliError::Lilim)?;
        std::fs::write(&a.output, &bytes)?;
        io.errln(format_args!("wrote {} ({} bytes)", a.output.display(), bytes.len()));
        return Ok(());
    }
    let window = export_window(&s, framing, None)?;
    export_framed(&s, &a.output, window, io)
}
