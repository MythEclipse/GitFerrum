use crate::git::error::GitError;

/// The largest payload a single pkt-line can carry: the 4-byte length prefix is part of the
/// 65520-byte limit.
pub const MAX_PAYLOAD: usize = 65_520 - 4;

/// A pkt-line framing token.
#[derive(Debug, PartialEq, Eq)]
pub enum Packet<'a> {
    Data(&'a [u8]),
    Flush,
    Delim,
    ResponseEnd,
}

/// Reads pkt-lines from a request body. After a flush packet the reader stops at the start of
/// whatever follows (in `receive-pack`, the packfile itself).
pub struct Reader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    pub fn remaining(&self) -> &'a [u8] {
        &self.data[self.position..]
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Result<Option<Packet<'a>>, GitError> {
        if self.position >= self.data.len() {
            return Ok(None);
        }
        let header = self
            .data
            .get(self.position..self.position + 4)
            .ok_or_else(|| GitError::protocol("truncated pkt-line header"))?;
        let header =
            std::str::from_utf8(header).map_err(|_| GitError::protocol("pkt-line header is not valid hexadecimal"))?;
        let length = usize::from_str_radix(header, 16)
            .map_err(|_| GitError::protocol("pkt-line header is not valid hexadecimal"))?;

        match length {
            0 => {
                self.position += 4;
                Ok(Some(Packet::Flush))
            }
            1 => {
                self.position += 4;
                Ok(Some(Packet::Delim))
            }
            2 => {
                self.position += 4;
                Ok(Some(Packet::ResponseEnd))
            }
            3 => Err(GitError::protocol("pkt-line length 3 is not allowed")),
            length if length > 65_520 => Err(GitError::protocol("pkt-line exceeds 65520 bytes")),
            length => {
                let end = self.position + length;
                let payload = self
                    .data
                    .get(self.position + 4..end)
                    .ok_or_else(|| GitError::protocol("truncated pkt-line payload"))?;
                self.position = end;
                Ok(Some(Packet::Data(payload)))
            }
        }
    }
}

/// Encodes one pkt-line.
pub fn line(payload: &[u8]) -> Vec<u8> {
    debug_assert!(payload.len() <= MAX_PAYLOAD);
    let mut out = Vec::with_capacity(payload.len() + 4);
    out.extend_from_slice(format!("{:04x}", payload.len() + 4).as_bytes());
    out.extend_from_slice(payload);

    out
}

pub fn line_str(payload: &str) -> Vec<u8> {
    line(payload.as_bytes())
}

pub fn flush() -> Vec<u8> {
    b"0000".to_vec()
}

pub fn delim() -> Vec<u8> {
    b"0001".to_vec()
}

/// Appends `data` framed as side-band packets on `channel` (`1` pack data, `2` progress, `3`
/// errors). A side-band packet has one byte of payload used by the channel number.
pub fn sideband(out: &mut Vec<u8>, channel: u8, data: &[u8]) {
    let chunk_size = MAX_PAYLOAD - 1;
    for chunk in data.chunks(chunk_size) {
        let mut payload = Vec::with_capacity(chunk.len() + 1);
        payload.push(channel);
        payload.extend_from_slice(chunk);
        out.extend_from_slice(&line(&payload));
    }
}

/// Interprets a pkt-line payload as text, dropping a single trailing newline.
pub fn text(payload: &[u8]) -> Result<&str, GitError> {
    let payload = payload.strip_suffix(b"\n").unwrap_or(payload);
    std::str::from_utf8(payload).map_err(|_| GitError::protocol("pkt-line is not valid UTF-8"))
}

pub fn hex_id(id: &gix::hash::oid) -> String {
    id.to_hex().to_string()
}
