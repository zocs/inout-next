use bytes::Bytes;
use flate2::{write::GzEncoder, Compression};
use std::io::{self, Write};

/// Optional output is bounded before a compressed representation is retained.
/// Exhausting the available resource budget leaves the original usable.
pub(super) fn compress(bytes: &[u8], maximum: usize) -> Option<Bytes> {
    if maximum == 0 {
        return None;
    }
    let mut encoder = GzEncoder::new(
        LimitedOutput {
            bytes: Vec::new(),
            maximum,
        },
        Compression::default(),
    );
    encoder.write_all(bytes).ok()?;
    let output = encoder.finish().ok()?.bytes;
    if output.len() >= bytes.len() {
        return None;
    }
    // Do not retain unused Vec capacity as part of the cached representation.
    Some(Bytes::from(output.into_boxed_slice()))
}

struct LimitedOutput {
    bytes: Vec<u8>,
    maximum: usize,
}

impl Write for LimitedOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.maximum - self.bytes.len() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "public resource compression budget exhausted",
            ));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
